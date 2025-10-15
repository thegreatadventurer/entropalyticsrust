use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }
    
    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatLogUpload {
    pub content: String,
    pub player_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitoringSettings {
    pub chat_monitoring_enabled: bool,
    pub ocr_monitoring_enabled: bool,
    pub account_items_monitoring_enabled: bool,
    pub log_file_path: Option<String>,
    pub entropia_window_title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiningAnalysis {
    pub total_sessions: i64,
    pub total_claims: i64,
    pub total_cost: f64,
    pub total_return: f64,
    pub profit_loss: f64,
    pub average_return_per_session: f64,
    pub most_common_resources: Vec<ResourceSummary>,
    pub location_analysis: Vec<LocationSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceSummary {
    pub name: String,
    pub total_quantity: i32,
    pub total_value: f64,
    pub claim_count: i64,
    pub average_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocationSummary {
    pub location: String,
    pub session_count: i64,
    pub total_cost: f64,
    pub total_return: f64,
    pub profit_loss: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatAnalysis {
    pub total_messages: i64,
    pub channels: Vec<ChannelSummary>,
    pub top_senders: Vec<SenderSummary>,
    pub mining_mentions: Vec<MiningMention>,
    pub trading_mentions: Vec<TradingMention>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChannelSummary {
    pub channel: String,
    pub message_count: i64,
    pub unique_senders: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SenderSummary {
    pub sender: String,
    pub message_count: i64,
    pub channels: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiningMention {
    pub timestamp: DateTime<Utc>,
    pub channel: String,
    pub sender: String,
    pub message: String,
    pub resource_name: Option<String>,
    pub quantity: Option<i32>,
    pub value: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingMention {
    pub timestamp: DateTime<Utc>,
    pub channel: String,
    pub sender: String,
    pub message: String,
    pub item_name: Option<String>,
    pub price: Option<f64>,
    pub quantity: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemAnalysis {
    pub item_id: Uuid,
    pub name: String,
    pub category: String,
    pub total_quantity: i32,
    pub last_seen: DateTime<Utc>,
    pub sources: Vec<String>,
    pub value_estimate: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiPage {
    pub id: Uuid,
    pub title: String,
    pub content: String,
    pub category: String,
    pub tags: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub author_id: Uuid,
    pub is_community: bool,
    pub society_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocietyInfo {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub member_count: i64,
    pub share_to_community: bool,
    pub created_at: DateTime<Utc>,
}