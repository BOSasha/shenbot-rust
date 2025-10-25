pub mod handler;
pub mod commands;
pub mod stream_notifier;

use anyhow::Result;
use teloxide::prelude::*;
use crate::config::Config;

pub async fn run(config: Config) -> Result<()> {
    let bot = Bot::new(&config.telegram_bot_token);
    
    handler::run_bot(bot, config).await
}