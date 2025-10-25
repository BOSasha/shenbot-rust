use anyhow::Result;
use teloxide::prelude::*;
use teloxide::types::ChatId;
use std::sync::Arc;

use crate::config::Config;
use crate::common::ddstats::DDStatsCache;
use super::commands;
use crate::telegram::stream_notifier;

pub async fn run_bot(bot: Bot, config: Config) -> Result<()> {
    let config = Arc::new(config);
    let ddstats = Arc::new(DDStatsCache::new());

    // --- Запуск стрим-нотификатора ---
    let notifier_bot = bot.clone();
    let notifier_config = Arc::clone(&config);
    tokio::spawn(async move {
        let mut notifier = stream_notifier::StreamNotifier::new(
            notifier_bot,
            notifier_config.telegram_chat_id,
            notifier_config.telegram_message_thread_id,
            notifier_config.twitch_client_id.clone(),
            notifier_config.twitch_client_secret.clone(),
            "shenfrush".to_string(), // можно вынести в конфиг, если нужно
        );
        notifier.start().await;
    });

    // --- Основная логика телеграм-бота ---
    let filter_config = Arc::clone(&config);
    let filter_ddstats = Arc::clone(&ddstats);
    let handler_config = Arc::clone(&config);
    let handler_ddstats = Arc::clone(&ddstats);
    
    let handler = dptree::entry()
        .branch(Update::filter_message()
            .filter_async(move |msg: Message| {
                let config = Arc::clone(&filter_config);
                let ddstats = Arc::clone(&filter_ddstats);
                
                async move {
                    // Фильтрация по чату и треду
                    if msg.chat.id.0 != config.telegram_chat_id {
                        return false;
                    }

                    if let Some(thread_id) = msg.thread_id {
                        if thread_id != config.telegram_target_thread_id {
                            return false;
                        }
                    }

                    true
                }
            })
            .endpoint(move |bot: Bot, msg: Message| {
                let config = Arc::clone(&handler_config);
                let ddstats = Arc::clone(&handler_ddstats);
                
                async move {
                    // Обработка команд
                    if let Some(text) = msg.text() {
                        if text.starts_with('/') {
                            return commands::handle_command(&bot, &msg, &config, &ddstats).await;
                        }
                    }
                    
                    Ok(())
                }
            })
        );
    
    let mut dispatcher = Dispatcher::builder(bot, handler)
        .enable_ctrlc_handler()
        .build();
    
    dispatcher.dispatch().await;

    Ok(())
}
