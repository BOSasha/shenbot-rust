use thiserror::Error;

#[derive(Error, Debug)]
pub enum BotError {
    #[error("Database error: {0}")]
    Database(#[from] mongodb::error::Error),
    
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    
    #[error("Discord API error: {0}")]
    Discord(#[from] serenity::Error),
    
    #[error("Telegram API error: {0}")]
    Telegram(String),
    
    #[error("Configuration error: {0}")]
    Config(String),
    
    #[error("Invalid input: {0}")]
    InvalidInput(String),
    
    #[error("Rate limit exceeded")]
    RateLimit,
    
    #[error("Permission denied")]
    PermissionDenied,
    
    #[error("Unknown error: {0}")]
    Unknown(String),
}

pub type BotResult<T> = Result<T, BotError>;