use anyhow::Result;
use tracing::info;

mod config;
mod errors;
mod logging;
mod common;
mod discord;
mod telegram;
mod twitch;

use config::Config;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize environment variables
    dotenvy::dotenv().ok();
    
    // Setup logging
    logging::init_logging()?;
    info!("Starting BotFRusH Multi-Bot System");
    
    // Load configuration
    let config = Config::load()?;
    info!("Configuration loaded successfully");
    
    // Initialize shared resources
    let db_client = common::utils::init_mongodb(&config.mongo_uri).await?;
    info!("MongoDB connection established");
    
    // Start all bots concurrently
    let discord_handle = tokio::spawn({
        let config = config.clone();
        let db_client = db_client.clone();
        async move {
            match discord::run(config, db_client).await {
                Ok(_) => info!("Discord bot stopped gracefully"),
                Err(e) => tracing::error!("Discord bot error: {}", e),
            }
        }
    });
    
    let telegram_handle = tokio::spawn({
        let config = config.clone();
        async move {
            match telegram::run(config).await {
                Ok(_) => info!("Telegram bot stopped gracefully"),
                Err(e) => tracing::error!("Telegram bot error: {}", e),
            }
        }
    });
    
    let twitch_handle = tokio::spawn({
        let config = config.clone();
        async move {
            match twitch::run(config).await {
                Ok(_) => info!("Twitch bots stopped gracefully"),
                Err(e) => tracing::error!("Twitch bot error: {}", e),
            }
        }
    });
    
    // Wait for all bots (they should run indefinitely)
    let _ = tokio::try_join!(discord_handle, telegram_handle, twitch_handle)?;
    
    info!("All bots have stopped");
    Ok(())
}