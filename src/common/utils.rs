use anyhow::{Context, Result};
use mongodb::{Client, Database};
use std::fs;
use std::sync::Arc;
use parking_lot::RwLock;

/// Initialize MongoDB connection
pub async fn init_mongodb(uri: &str) -> Result<Database> {
    let client = Client::with_uri_str(uri)
        .await
        .context("Failed to connect to MongoDB")?;
    
    let db = client.database("shenbot");
    
    // Test connection
    db.list_collection_names(None)
        .await
        .context("Failed to verify MongoDB connection")?;
    
    Ok(db)
}

/// Load banned words from file
pub fn load_banned_words(path: &str) -> Result<Vec<String>> {
    let content = fs::read_to_string(path)
        .context("Failed to read banwords.txt")?;
    
    Ok(content
        .lines()
        .map(|line| line.trim().to_lowercase())
        .filter(|line| !line.is_empty())
        .collect())
}

/// Load fairy tales from JSON
pub fn load_fairytales(path: &str) -> Result<Vec<serde_json::Value>> {
    let content = fs::read_to_string(path)
        .context("Failed to read fairytales.json")?;
    
    let tales: Vec<serde_json::Value> = serde_json::from_str(&content)
        .context("Failed to parse fairytales.json")?;
    
    Ok(tales)
}

/// Sanitize input to prevent injection attacks
pub fn sanitize_input(input: &str, max_length: usize) -> String {
    input
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace() || "-_.,!?".contains(*c))
        .take(max_length)
        .collect()
}

/// Check if string contains banned words
pub fn contains_banned_word(text: &str, banned_words: &[String]) -> bool {
    let text_lower = text.to_lowercase();
    banned_words.iter().any(|word| text_lower.contains(word))
}

/// Calculate XP needed for level
pub fn xp_for_level(level: i64) -> i64 {
    (level * 100) + 200
}

/// Get flag emoji for country code
pub fn get_flag(country: &str) -> &'static str {
    use crate::common::types::FLAGS;
    FLAGS.iter()
        .find(|(code, _)| *code == country)
        .map(|(_, flag)| *flag)
        .unwrap_or("🌐")
}