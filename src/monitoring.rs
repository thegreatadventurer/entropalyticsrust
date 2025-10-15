use anyhow::Result;
use notify::{Watcher, RecursiveMode, Event, EventKind};
use std::path::Path;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};
use tracing::{info, warn, error};
use crate::config::Config;
use crate::database::PgPool;
use crate::analysis::ChatAnalyzer;

pub struct FileMonitor {
    config: Config,
    db_pool: PgPool,
    chat_analyzer: ChatAnalyzer,
}

impl FileMonitor {
    pub fn new(config: Config, db_pool: PgPool) -> Result<Self> {
        Ok(Self {
            chat_analyzer: ChatAnalyzer::new()?,
            config,
            db_pool,
        })
    }
    
    pub async fn start_chat_monitoring(&self, player_id: uuid::Uuid) -> Result<()> {
        let log_path = Path::new(&self.config.log_file_path);
        
        if !log_path.exists() {
            warn!("Chat log file does not exist: {}", log_path.display());
            return Ok(());
        }
        
        info!("Starting chat log monitoring for player: {}", player_id);
        
        // Create a channel for file events
        let (tx, mut rx) = mpsc::channel(100);
        
        // Create file watcher
        let mut watcher = notify::recommended_watcher(move |res: Result<Event, notify::Error>| {
            match res {
                Ok(event) => {
                    if let EventKind::Modify(_) = event.kind {
                        if let Err(e) = tx.try_send(event) {
                            error!("Failed to send file event: {}", e);
                        }
                    }
                }
                Err(e) => error!("File watcher error: {}", e),
            }
        })?;
        
        watcher.watch(log_path, RecursiveMode::NonRecursive)?;
        
        // Process file events
        while let Some(event) = rx.recv().await {
            if let Err(e) = self.process_chat_log_update(player_id).await {
                error!("Failed to process chat log update: {}", e);
            }
        }
        
        Ok(())
    }
    
    async fn process_chat_log_update(&self, player_id: uuid::Uuid) -> Result<()> {
        // Read the last few lines of the chat log
        let log_content = self.read_last_lines(&self.config.log_file_path, 10).await?;
        
        // Parse new chat entries
        let new_entries = self.parse_chat_log(&log_content, player_id).await?;
        
        // Store in database
        for entry in new_entries {
            if let Err(e) = crate::database::operations::create_chat_log(&self.db_pool, &entry).await {
                error!("Failed to store chat log entry: {}", e);
            }
        }
        
        Ok(())
    }
    
    async fn read_last_lines(&self, file_path: &str, lines: usize) -> Result<String> {
        use std::fs::File;
        use std::io::{BufRead, BufReader};
        
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        
        let all_lines: Vec<String> = reader.lines().collect::<Result<Vec<_>, _>>()?;
        let start = if all_lines.len() > lines {
            all_lines.len() - lines
        } else {
            0
        };
        
        Ok(all_lines[start..].join("\n"))
    }
    
    async fn parse_chat_log(&self, content: &str, player_id: uuid::Uuid) -> Result<Vec<crate::database::models::ChatLog>> {
        let mut entries = Vec::new();
        
        for line in content.lines() {
            if let Some(entry) = self.parse_chat_line(line, player_id).await? {
                entries.push(entry);
            }
        }
        
        Ok(entries)
    }
    
    async fn parse_chat_line(&self, line: &str, player_id: uuid::Uuid) -> Result<Option<crate::database::models::ChatLog>> {
        // Parse Entropia chat log format
        // Example: [2024-01-01 12:00:00] [Global] PlayerName: Hello world!
        let re = regex::Regex::new(r"\[(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2})\] \[(\w+)\] ([^:]+): (.+)")?;
        
        if let Some(captures) = re.captures(line) {
            let timestamp_str = captures.get(1)?.as_str();
            let channel = captures.get(2)?.as_str().to_string();
            let sender = captures.get(3)?.as_str().to_string();
            let message = captures.get(4)?.as_str().to_string();
            
            let timestamp = chrono::NaiveDateTime::parse_from_str(timestamp_str, "%Y-%m-%d %H:%M:%S")?
                .and_utc();
            
            return Ok(Some(crate::database::models::ChatLog {
                id: uuid::Uuid::new_v4(),
                player_id,
                timestamp,
                channel,
                sender,
                message,
                raw_line: line.to_string(),
            }));
        }
        
        Ok(None)
    }
}

pub struct OCRMonitor {
    config: Config,
    db_pool: PgPool,
}

impl OCRMonitor {
    pub fn new(config: Config, db_pool: PgPool) -> Self {
        Self { config, db_pool }
    }
    
    pub async fn start_ocr_monitoring(&self, player_id: uuid::Uuid) -> Result<()> {
        info!("Starting OCR monitoring for player: {}", player_id);
        
        loop {
            if let Err(e) = self.capture_and_analyze_screen(player_id).await {
                error!("OCR monitoring error: {}", e);
            }
            
            sleep(Duration::from_millis(self.config.monitoring_interval_ms)).await;
        }
    }
    
    async fn capture_and_analyze_screen(&self, player_id: uuid::Uuid) -> Result<()> {
        // This would integrate with screen capture and OCR libraries
        // For now, this is a placeholder implementation
        
        // In a real implementation, you would:
        // 1. Capture the Entropia Universe window
        // 2. Use OCR to extract text
        // 3. Parse the text for relevant information
        // 4. Store in database
        
        info!("OCR monitoring tick for player: {}", player_id);
        Ok(())
    }
}

pub struct AccountItemsMonitor {
    config: Config,
    db_pool: PgPool,
}

impl AccountItemsMonitor {
    pub fn new(config: Config, db_pool: PgPool) -> Self {
        Self { config, db_pool }
    }
    
    pub async fn start_account_monitoring(&self, player_id: uuid::Uuid) -> Result<()> {
        info!("Starting account items monitoring for player: {}", player_id);
        
        loop {
            if let Err(e) = self.check_account_items(player_id).await {
                error!("Account monitoring error: {}", e);
            }
            
            sleep(Duration::from_millis(self.config.monitoring_interval_ms)).await;
        }
    }
    
    async fn check_account_items(&self, player_id: uuid::Uuid) -> Result<()> {
        // This would integrate with web scraping or API calls
        // to check the EntropiaUniverse.com account items page
        
        info!("Account items monitoring tick for player: {}", player_id);
        Ok(())
    }
}