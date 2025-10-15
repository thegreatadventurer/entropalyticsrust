use crate::database::{self, models::*};
use crate::models::*;
use anyhow::Result;
use chrono::{DateTime, Utc};
use regex::Regex;
use std::collections::HashMap;
use sqlx::PgPool;

pub struct ChatAnalyzer {
    mining_regex: Regex,
    trading_regex: Regex,
    resource_regex: Regex,
    price_regex: Regex,
}

impl ChatAnalyzer {
    pub fn new() -> Result<Self> {
        Ok(Self {
            mining_regex: Regex::new(r"(?i)(mining|mined|claim|resource|ore|enmatter|find|extract)")?,
            trading_regex: Regex::new(r"(?i)(selling|buying|trade|auction|price|ped|tt)")?,
            resource_regex: Regex::new(r"(?i)(\w+ite|\w+ium|\w+en|\w+stone|\w+oil)")?,
            price_regex: Regex::new(r"(\d+(?:\.\d+)?)\s*(?:ped|pec)")?,
        })
    }
    
    pub async fn analyze_chat_logs(
        &self,
        pool: &PgPool,
        player_id: uuid::Uuid,
        limit: Option<i64>
    ) -> Result<ChatAnalysis> {
        let logs = database::operations::get_chat_logs_by_player(pool, player_id, limit).await?;
        
        let total_messages = logs.len() as i64;
        
        // Analyze channels
        let mut channel_stats: HashMap<String, (i64, std::collections::HashSet<String>)> = HashMap::new();
        let mut sender_stats: HashMap<String, (i64, std::collections::HashSet<String>)> = HashMap::new();
        let mut mining_mentions = Vec::new();
        let mut trading_mentions = Vec::new();
        
        for log in &logs {
            // Channel analysis
            let entry = channel_stats.entry(log.channel.clone()).or_insert((0, std::collections::HashSet::new()));
            entry.0 += 1;
            entry.1.insert(log.sender.clone());
            
            // Sender analysis
            let entry = sender_stats.entry(log.sender.clone()).or_insert((0, std::collections::HashSet::new()));
            entry.0 += 1;
            entry.1.insert(log.channel.clone());
            
            // Mining analysis
            if self.mining_regex.is_match(&log.message) {
                let resource_name = self.extract_resource_name(&log.message);
                let quantity = self.extract_quantity(&log.message);
                let value = self.extract_price(&log.message);
                
                mining_mentions.push(MiningMention {
                    timestamp: log.timestamp,
                    channel: log.channel.clone(),
                    sender: log.sender.clone(),
                    message: log.message.clone(),
                    resource_name,
                    quantity,
                    value,
                });
            }
            
            // Trading analysis
            if self.trading_regex.is_match(&log.message) {
                let item_name = self.extract_item_name(&log.message);
                let price = self.extract_price(&log.message);
                let quantity = self.extract_quantity(&log.message);
                
                trading_mentions.push(TradingMention {
                    timestamp: log.timestamp,
                    channel: log.channel.clone(),
                    sender: log.sender.clone(),
                    message: log.message.clone(),
                    item_name,
                    price,
                    quantity,
                });
            }
        }
        
        // Convert to response format
        let channels: Vec<ChannelSummary> = channel_stats
            .into_iter()
            .map(|(channel, (message_count, senders))| ChannelSummary {
                channel,
                message_count,
                unique_senders: senders.len() as i64,
            })
            .collect();
        
        let top_senders: Vec<SenderSummary> = sender_stats
            .into_iter()
            .map(|(sender, (message_count, channels))| SenderSummary {
                sender,
                message_count,
                channels: channels.into_iter().collect(),
            })
            .collect();
        
        Ok(ChatAnalysis {
            total_messages,
            channels,
            top_senders,
            mining_mentions,
            trading_mentions,
        })
    }
    
    fn extract_resource_name(&self, message: &str) -> Option<String> {
        if let Some(captures) = self.resource_regex.captures(message) {
            Some(captures.get(1)?.as_str().to_string())
        } else {
            None
        }
    }
    
    fn extract_quantity(&self, message: &str) -> Option<i32> {
        let quantity_regex = Regex::new(r"(\d+)\s*(?:x|units?|pcs?)").unwrap();
        if let Some(captures) = quantity_regex.captures(message) {
            captures.get(1)?.as_str().parse().ok()
        } else {
            None
        }
    }
    
    fn extract_price(&self, message: &str) -> Option<f64> {
        if let Some(captures) = self.price_regex.captures(message) {
            captures.get(1)?.as_str().parse().ok()
        } else {
            None
        }
    }
    
    fn extract_item_name(&self, message: &str) -> Option<String> {
        // Simple heuristic to extract item names
        let words: Vec<&str> = message.split_whitespace().collect();
        for (i, word) in words.iter().enumerate() {
            if word.to_lowercase().contains("selling") || word.to_lowercase().contains("buying") {
                if i + 1 < words.len() {
                    return Some(words[i + 1].to_string());
                }
            }
        }
        None
    }
}

pub struct MiningAnalyzer;

impl MiningAnalyzer {
    pub async fn analyze_mining_data(
        &self,
        pool: &PgPool,
        player_id: uuid::Uuid,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>
    ) -> Result<MiningAnalysis> {
        // Get mining sessions
        let sessions = self.get_mining_sessions(pool, player_id, start_date, end_date).await?;
        let total_sessions = sessions.len() as i64;
        
        // Get mining claims
        let claims = self.get_mining_claims(pool, player_id, start_date, end_date).await?;
        let total_claims = claims.len() as i64;
        
        // Calculate totals
        let total_cost: f64 = sessions.iter().map(|s| s.total_cost.unwrap_or(0.0)).sum();
        let total_return: f64 = sessions.iter().map(|s| s.total_return.unwrap_or(0.0)).sum();
        let profit_loss = total_return - total_cost;
        let average_return_per_session = if total_sessions > 0 {
            total_return / total_sessions as f64
        } else {
            0.0
        };
        
        // Analyze resources
        let most_common_resources = self.analyze_resources(&claims).await?;
        
        // Analyze locations
        let location_analysis = self.analyze_locations(&sessions).await?;
        
        Ok(MiningAnalysis {
            total_sessions,
            total_claims,
            total_cost,
            total_return,
            profit_loss,
            average_return_per_session,
            most_common_resources,
            location_analysis,
        })
    }
    
    async fn get_mining_sessions(
        &self,
        pool: &PgPool,
        player_id: uuid::Uuid,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>
    ) -> Result<Vec<MiningSession>> {
        let mut query = "SELECT * FROM mining_sessions WHERE player_id = $1".to_string();
        let mut params: Vec<Box<dyn sqlx::postgres::PgHasArrayType + Send + Sync>> = vec![Box::new(player_id)];
        let mut param_count = 1;
        
        if let Some(start) = start_date {
            param_count += 1;
            query.push_str(&format!(" AND start_time >= ${}", param_count));
            params.push(Box::new(start));
        }
        
        if let Some(end) = end_date {
            param_count += 1;
            query.push_str(&format!(" AND start_time <= ${}", param_count));
            params.push(Box::new(end));
        }
        
        query.push_str(" ORDER BY start_time DESC");
        
        // For now, return empty vector - this would need proper parameterized query
        Ok(vec![])
    }
    
    async fn get_mining_claims(
        &self,
        pool: &PgPool,
        player_id: uuid::Uuid,
        start_date: Option<DateTime<Utc>>,
        end_date: Option<DateTime<Utc>>
    ) -> Result<Vec<MiningClaim>> {
        // Similar to get_mining_sessions but for claims
        Ok(vec![])
    }
    
    async fn analyze_resources(&self, claims: &[MiningClaim]) -> Result<Vec<ResourceSummary>> {
        let mut resource_stats: HashMap<String, (i32, f64, i64)> = HashMap::new();
        
        for claim in claims {
            let entry = resource_stats.entry(claim.resource_name.clone()).or_insert((0, 0.0, 0));
            entry.0 += claim.quantity;
            entry.1 += claim.value;
            entry.2 += 1;
        }
        
        let mut summaries: Vec<ResourceSummary> = resource_stats
            .into_iter()
            .map(|(name, (total_quantity, total_value, claim_count))| ResourceSummary {
                name,
                total_quantity,
                total_value,
                claim_count,
                average_value: if claim_count > 0 { total_value / claim_count as f64 } else { 0.0 },
            })
            .collect();
        
        summaries.sort_by(|a, b| b.total_value.partial_cmp(&a.total_value).unwrap_or(std::cmp::Ordering::Equal));
        
        Ok(summaries)
    }
    
    async fn analyze_locations(&self, sessions: &[MiningSession]) -> Result<Vec<LocationSummary>> {
        let mut location_stats: HashMap<String, (i64, f64, f64)> = HashMap::new();
        
        for session in sessions {
            if let Some(location) = &session.location {
                let entry = location_stats.entry(location.clone()).or_insert((0, 0.0, 0.0));
                entry.0 += 1;
                entry.1 += session.total_cost.unwrap_or(0.0);
                entry.2 += session.total_return.unwrap_or(0.0);
            }
        }
        
        let summaries: Vec<LocationSummary> = location_stats
            .into_iter()
            .map(|(location, (session_count, total_cost, total_return))| LocationSummary {
                location,
                session_count,
                total_cost,
                total_return,
                profit_loss: total_return - total_cost,
            })
            .collect();
        
        Ok(summaries)
    }
    
    pub async fn parse_chat_line(&self, line: &str, player_id: uuid::Uuid) -> Result<Option<crate::database::models::ChatLog>> {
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