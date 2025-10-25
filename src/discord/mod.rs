pub mod handler;
pub mod commands;
pub mod xp_system;

use anyhow::Result;
use serenity::all::GatewayIntents;
use serenity::Client;
use mongodb::Database;
use crate::config::Config;

pub async fn run(config: Config, db: Database) -> Result<()> {
    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT
        | GatewayIntents::GUILD_MEMBERS
        | GatewayIntents::GUILD_PRESENCES;
    
    let mut client = Client::builder(&config.discord_token, intents)
        .event_handler(handler::Handler::new(config, db))
        .await?;
    
    client.start().await?;
    Ok(())
}