use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub web_port: u16,
    pub web_host: String,
    pub jwt_secret: String,
    pub ocr_confidence_threshold: f32,
    pub monitoring_interval_ms: u64,
    pub max_file_size_mb: u64,
    pub log_file_path: String,
    pub entropia_window_title: String,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        // Load from environment variables
        dotenvy::dotenv().ok();
        
        let config = Config {
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgresql://neondb_owner:npg_Q2djnZS5BwmK@ep-curly-salad-adxymbhv-pooler.c-2.us-east-1.aws.neon.tech/neondb?sslmode=require&channel_binding=require".to_string()),
            web_port: env::var("WEB_PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()?,
            web_host: env::var("WEB_HOST")
                .unwrap_or_else(|_| "0.0.0.0".to_string()),
            jwt_secret: env::var("JWT_SECRET")
                .unwrap_or_else(|_| "your-secret-key-here".to_string()),
            ocr_confidence_threshold: env::var("OCR_CONFIDENCE_THRESHOLD")
                .unwrap_or_else(|_| "0.7".to_string())
                .parse()?,
            monitoring_interval_ms: env::var("MONITORING_INTERVAL_MS")
                .unwrap_or_else(|_| "1000".to_string())
                .parse()?,
            max_file_size_mb: env::var("MAX_FILE_SIZE_MB")
                .unwrap_or_else(|_| "10".to_string())
                .parse()?,
            log_file_path: env::var("LOG_FILE_PATH")
                .unwrap_or_else(|_| "chat.log".to_string()),
            entropia_window_title: env::var("ENTROPIA_WINDOW_TITLE")
                .unwrap_or_else(|_| "Entropia Universe".to_string()),
        };
        
        Ok(config)
    }
}