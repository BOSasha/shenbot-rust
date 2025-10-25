use anyhow::{Context, Result};
use serde::Deserialize;
use std::env;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    // Discord
    pub discord_token: String,
    pub discord_log_channel: u64,
    pub discord_welcome_channel: u64,
    pub discord_commands_channel: u64,
    
    // Telegram
    pub telegram_bot_token: String,
    pub telegram_chat_id: i64,
    pub telegram_message_thread_id: i32,
    pub telegram_target_thread_id: i32,
    
    // Twitch
    pub twitch_bot_token: String,
    pub twitch_client_id: String,
    pub twitch_client_secret: String,
    pub twitch_channel_1: String,
    pub twitch_channel_2: String,
    
    // Optional
    pub gemini_api_key: Option<String>,
    
    // MongoDB
    pub mongo_uri: String,
}

impl Config {
    /// Load configuration from environment variables
    pub fn load() -> Result<Self> {
        Ok(Self {
            discord_token: env::var("DISCORD_TOKEN")
                .context("DISCORD_TOKEN not set")?,
            discord_log_channel: env::var("DISCORD_LOG_CHANNEL")
                .context("DISCORD_LOG_CHANNEL not set")?
                .parse()
                .context("Invalid DISCORD_LOG_CHANNEL")?,
            discord_welcome_channel: env::var("DISCORD_WELCOME_CHANNEL")
                .context("DISCORD_WELCOME_CHANNEL not set")?
                .parse()
                .context("Invalid DISCORD_WELCOME_CHANNEL")?,
            discord_commands_channel: env::var("DISCORD_COMMANDS_CHANNEL")
                .context("DISCORD_COMMANDS_CHANNEL not set")?
                .parse()
                .context("Invalid DISCORD_COMMANDS_CHANNEL")?,
            
            telegram_bot_token: env::var("TELEGRAM_BOT_TOKEN")
                .context("TELEGRAM_BOT_TOKEN not set")?,
            telegram_chat_id: env::var("TELEGRAM_CHAT_ID")
                .context("TELEGRAM_CHAT_ID not set")?
                .parse()
                .context("Invalid TELEGRAM_CHAT_ID")?,
            telegram_message_thread_id: env::var("TELEGRAM_MESSAGE_THREAD_ID")
                .context("TELEGRAM_MESSAGE_THREAD_ID not set")?
                .parse()
                .context("Invalid TELEGRAM_MESSAGE_THREAD_ID")?,
            telegram_target_thread_id: env::var("TELEGRAM_TARGET_THREAD_ID")
                .context("TELEGRAM_TARGET_THREAD_ID not set")?
                .parse()
                .context("Invalid TELEGRAM_TARGET_THREAD_ID")?,
            
            twitch_bot_token: env::var("TWITCH_BOT_TOKEN")
                .context("TWITCH_BOT_TOKEN not set")?,
            twitch_client_id: env::var("TWITCH_CLIENT_ID")
                .context("TWITCH_CLIENT_ID not set")?,
            twitch_client_secret: env::var("TWITCH_CLIENT_SECRET")
                .context("TWITCH_CLIENT_SECRET not set")?,
            twitch_channel_1: env::var("TWITCH_CHANNEL_1")
                .unwrap_or_else(|_| "bosasha".to_string()),
            twitch_channel_2: env::var("TWITCH_CHANNEL_2")
                .unwrap_or_else(|_| "towarish1".to_string()),
            
            gemini_api_key: env::var("GEMINI_API_KEY").ok(),
            
            mongo_uri: env::var("MONGO_URI")
                .context("MONGO_URI not set")?,
        })
    }
}