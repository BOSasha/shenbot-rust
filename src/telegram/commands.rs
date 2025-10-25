use anyhow::Result;
use teloxide::prelude::*;
use teloxide::types::ParseMode;
use std::sync::Arc;

use crate::config::Config;
use crate::common::ddstats::DDStatsCache;
use crate::common::utils;

pub async fn handle_command(
    bot: &Bot,
    msg: &Message,
    config: &Arc<Config>,
    ddstats: &Arc<DDStatsCache>,
) -> Result<()> {
    let text = msg.text().unwrap_or("");
    let parts: Vec<&str> = text.splitn(2, ' ').collect();
    let command = parts[0].trim_start_matches('/');
    let args = parts.get(1).unwrap_or(&"").trim();
    
    match command {
        "help" => help_command(bot, msg).await?,
        "stat" => stat_command(bot, msg, args, ddstats).await?,
        "map" => map_command(bot, msg, args, ddstats).await?,
        "choose" => choose_command(bot, msg, args).await?,
        "roll" => roll_command(bot, msg).await?,
        "coin" => coin_command(bot, msg).await?,
        "8ball" => ball8_command(bot, msg).await?,
        _ => {}
    }
    
    Ok(())
}

async fn help_command(bot: &Bot, msg: &Message) -> Result<()> {
    let help_text = "📜 <b>Доступные команды:</b>\n\
        /stat <code>ник</code> - Статистика игрока DDNet\n\
        /map <code>ник</code> - Узнать, на какой карте сейчас игрок DDNet\n\
        /choose вариант1 вариант2 ... - Выбрать случайный вариант\n\
        /roll - Кинуть кубик (1-100)\n\
        /coin - Орёл или решка\n\
        /8ball - Магический шар";
    
    bot.send_message(msg.chat.id, help_text)
        .parse_mode(ParseMode::Html)
        .await?;
    
    Ok(())
}

async fn stat_command(bot: &Bot, msg: &Message, args: &str, 
    ddstats: &Arc<DDStatsCache>) -> Result<()> {
    if args.is_empty() {
        bot.send_message(msg.chat.id, "❌ Укажи имя игрока: /stat <имя>").await?;
        return Ok(());
    }
    
    let stats = match ddstats.get_player_stats(args).await {
        Ok(s) => s,
        Err(_) => {
            bot.send_message(msg.chat.id, 
                format!("❌ Нет данных для <b>{}</b>.", args))
                .parse_mode(ParseMode::Html)
                .await?;
            return Ok(());
        }
    };
    
    let flag = utils::get_flag(&stats.favorite_server);
    let partner_info = stats.favorite_partner
        .map(|p| format!("{} {} — {} финишей", flag, p.name, p.finishes))
        .unwrap_or_else(|| "—".to_string());
    
    let text = format!(
        "📊 <b>{} {}</b>\n\n\
        👥 <b>Любимый тиммейт:</b> {}\n\
        🏆 <b>Поинты:</b> {} — #{}\n\
        🕒 <b>Часы за год:</b> {:.1} ч\n\
        🚀 <b>Первый финиш:</b> {}",
        flag, stats.name,
        partner_info,
        stats.points, stats.rank,
        stats.hours_played,
        stats.first_finish.unwrap_or_else(|| "—".to_string())
    );
    
    bot.send_message(msg.chat.id, text)
        .parse_mode(ParseMode::Html)
        .await?;
    
    Ok(())
}

async fn map_command(bot: &Bot, msg: &Message, args: &str, 
    ddstats: &Arc<DDStatsCache>) -> Result<()> {
    let nickname = if args.is_empty() { "ShenFRusH" } else { args };
    
    let map_info = match ddstats.get_player_map(nickname).await {
        Ok(info) => info,
        Err(_) => {
            bot.send_message(msg.chat.id, 
                format!("❌ Игрок <b>{}</b> не найден на серверах.", nickname))
                .parse_mode(ParseMode::Html)
                .await?;
            return Ok(());
        }
    };
    
    let stars = "★".repeat(map_info.difficulty as usize);
    let text = format!(
        "🗺️ <b>Карта:</b> <code>{}</code>\n\
        🏆 <b>Поинты:</b> <b>{}</b>\n\
        🎮 <b>Тип:</b> <b>{}</b>\n\
        🌟 <b>Сложность:</b> {}\n\
        🌐 <b>IP:</b> <code>{}</code>\n\
        🖥️ <b>Сервер:</b> <b>{}</b>",
        map_info.name,
        map_info.points,
        map_info.map_type,
        if stars.is_empty() { "—" } else { &stars },
        map_info.ip,
        map_info.server
    );
    
    bot.send_message(msg.chat.id, text)
        .parse_mode(ParseMode::Html)
        .await?;
    
    Ok(())
}

async fn choose_command(bot: &Bot, msg: &Message, args: &str) -> Result<()> {
    let options: Vec<&str> = args.split_whitespace().collect();
    
    if options.len() < 2 {
        bot.send_message(msg.chat.id, "❌ Использование: /choose вариант1 вариант2 ...").await?;
        return Ok(());
    }
    
    let choice = options[rand::random::<usize>() % options.len()];
    bot.send_message(msg.chat.id, format!("Я выбираю: <b>{}</b>", choice))
        .parse_mode(ParseMode::Html)
        .await?;
    
    Ok(())
}

async fn roll_command(bot: &Bot, msg: &Message) -> Result<()> {
    let number = rand::random::<u8>() % 100 + 1;
    bot.send_message(msg.chat.id, format!("🎲 Выпало число: <b>{}</b>", number))
        .parse_mode(ParseMode::Html)
        .await?;
    Ok(())
}

async fn coin_command(bot: &Bot, msg: &Message) -> Result<()> {
    let side = if rand::random::<bool>() { "Орёл" } else { "Решка" };
    bot.send_message(msg.chat.id, format!("🪙 Выпало: <b>{}</b>", side))
        .parse_mode(ParseMode::Html)
        .await?;
    Ok(())
}

async fn ball8_command(bot: &Bot, msg: &Message) -> Result<()> {
    let answers = [
        "Да", "Нет", "Возможно", "Спроси позже", 
        "Определённо", "Не сегодня", "Сомневаюсь", 
        "Скоро узнаешь", "Определенно да", "Определённо нет"
    ];
    let answer = answers[rand::random::<usize>() % answers.len()];
    bot.send_message(msg.chat.id, format!("🎱 {}", answer)).await?;
    Ok(())
}