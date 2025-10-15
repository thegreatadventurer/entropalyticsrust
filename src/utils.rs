use anyhow::Result;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

pub fn format_currency(amount: f64) -> String {
    format!("{:.2} PED", amount)
}

pub fn format_percentage(value: f64) -> String {
    format!("{:.2}%", value * 100.0)
}

pub fn format_quantity(quantity: i32) -> String {
    if quantity >= 1_000_000 {
        format!("{:.1}M", quantity as f64 / 1_000_000.0)
    } else if quantity >= 1_000 {
        format!("{:.1}K", quantity as f64 / 1_000.0)
    } else {
        quantity.to_string()
    }
}

pub fn parse_entropia_timestamp(timestamp_str: &str) -> Result<chrono::DateTime<chrono::Utc>> {
    // Parse various Entropia timestamp formats
    let formats = [
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M:%S%.3f",
        "%Y-%m-%dT%H:%M:%S%.3fZ",
        "%Y-%m-%dT%H:%M:%SZ",
    ];
    
    for format in &formats {
        if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(timestamp_str, format) {
            return Ok(dt.and_utc());
        }
    }
    
    Err(anyhow::anyhow!("Unable to parse timestamp: {}", timestamp_str))
}

pub fn extract_coordinates(text: &str) -> Option<(f64, f64)> {
    // Extract coordinates from text like "1234, 5678" or "1234.5, 5678.9"
    let re = regex::Regex::new(r"(\d+(?:\.\d+)?),\s*(\d+(?:\.\d+)?)").unwrap();
    
    if let Some(captures) = re.captures(text) {
        let x: f64 = captures.get(1)?.as_str().parse().ok()?;
        let y: f64 = captures.get(2)?.as_str().parse().ok()?;
        return Some((x, y));
    }
    
    None
}

pub fn extract_ped_value(text: &str) -> Option<f64> {
    // Extract PED values from text
    let re = regex::Regex::new(r"(\d+(?:\.\d+)?)\s*(?:ped|pec)").unwrap();
    
    if let Some(captures) = re.captures(text) {
        return captures.get(1)?.as_str().parse().ok();
    }
    
    None
}

pub fn extract_quantity(text: &str) -> Option<i32> {
    // Extract quantities from text
    let re = regex::Regex::new(r"(\d+)\s*(?:x|units?|pcs?|pieces?)").unwrap();
    
    if let Some(captures) = re.captures(text) {
        return captures.get(1)?.as_str().parse().ok();
    }
    
    None
}

pub fn sanitize_filename(filename: &str) -> String {
    // Remove or replace invalid filename characters
    filename
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c => c,
        })
        .collect()
}

pub fn calculate_hash(data: &[u8]) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    
    let mut hasher = DefaultHasher::new();
    data.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

pub fn validate_email(email: &str) -> bool {
    let re = regex::Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap();
    re.is_match(email)
}

pub fn validate_username(username: &str) -> bool {
    let re = regex::Regex::new(r"^[a-zA-Z0-9_-]{3,20}$").unwrap();
    re.is_match(username)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationParams {
    pub page: u32,
    pub per_page: u32,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            page: 1,
            per_page: 20,
        }
    }
}

impl PaginationParams {
    pub fn offset(&self) -> u32 {
        (self.page - 1) * self.per_page
    }
    
    pub fn limit(&self) -> u32 {
        self.per_page
    }
}

pub fn parse_pagination_params(query: &HashMap<String, String>) -> PaginationParams {
    let page = query
        .get("page")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    
    let per_page = query
        .get("per_page")
        .and_then(|s| s.parse().ok())
        .unwrap_or(20)
        .min(100); // Cap at 100 items per page
    
    PaginationParams { page, per_page }
}

pub fn generate_api_key() -> String {
    use rand::Rng;
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    const KEY_LENGTH: usize = 32;
    
    let mut rng = rand::thread_rng();
    (0..KEY_LENGTH)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

pub fn format_duration(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let secs = seconds % 60;
    
    if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, secs)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, secs)
    } else {
        format!("{}s", secs)
    }
}

pub fn calculate_profit_margin(cost: f64, return_value: f64) -> f64 {
    if cost == 0.0 {
        0.0
    } else {
        (return_value - cost) / cost
    }
}

pub fn calculate_tt_return_percentage(tt_value: f64, market_value: f64) -> f64 {
    if tt_value == 0.0 {
        0.0
    } else {
        market_value / tt_value
    }
}