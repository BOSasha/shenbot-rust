use anyhow::Result;
use serenity::model::prelude::*;
use serenity::prelude::*;
use serenity::builder::*;
use mongodb::Database;
use mongodb::bson::doc;
use std::sync::Arc;

use crate::config::Config;
use crate::common::ddstats::DDStatsCache;
use crate::common::types::UserData;
use crate::common::utils;
use super::xp_system::XPSystem;

const REQUIRED_ROLE: &str = "✭";
const MODERATOR_ROLE: &str = "🛡 Модератор";

pub async fn handle_command(
    ctx: &Context,
    msg: &Message,
    config: &Config,
    db: &Database,
    ddstats: &Arc<DDStatsCache>,
    xp_system: &Arc<XPSystem>,
) -> Result<()> {
    let parts: Vec<&str> = msg.content.splitn(2, ' ').collect();
    let command = parts[0].trim_start_matches('!').to_lowercase();
    let args = parts.get(1).unwrap_or(&"").trim();
    
    match command.as_str() {
        "ранг" => rank_command(ctx, msg, args, xp_system).await?,
        "топ" => top_command(ctx, msg, config, db).await?,
        "стат" => stat_command(ctx, msg, args, ddstats).await?,
        "помощь" | "help" => help_command(ctx, msg).await?,
        "модер" => moder_command(ctx, msg, config).await?,
        "снять" => remove_mod_command(ctx, msg, config).await?,
        "установить" => set_level_command(ctx, msg, args, db, xp_system).await?,
        "хот" => hot_command(ctx, msg, args).await?,
        "сказка" => fairytale_command(ctx, msg).await?,
        _ => {}
    }
    
    Ok(())
}

async fn rank_command(ctx: &Context, msg: &Message, args: &str, 
    xp_system: &Arc<XPSystem>) -> Result<()> {
    let target_user = if args.is_empty() {
        &msg.author
    } else {
        msg.mentions.first().unwrap_or(&msg.author)
    };
    
    let user_data = xp_system.get_user_data(&target_user.id.to_string()).await?;
    let next_level_xp = utils::xp_for_level(user_data.level);
    let xp_needed = next_level_xp - user_data.xp;
    
    let embed = CreateEmbed::new()
        .title(format!("Карточка игрока: {}", target_user.name))
        .color(0x0000FF)
        .thumbnail(target_user.avatar_url().unwrap_or_default())
        .field("Уровень", user_data.level.to_string(), true)
        .field("XP", format!("{} / {}", user_data.xp, next_level_xp), true)
        .field("До следующего уровня", format!("{} XP", xp_needed), false)
        .footer(CreateEmbedFooter::new("by BOSasha • Shenята | TWITCH"));
    
    msg.channel_id.send_message(&ctx.http, CreateMessage::new().embed(embed)).await?;
    Ok(())
}

async fn top_command(ctx: &Context, msg: &Message, config: &Config, 
    db: &Database) -> Result<()> {
    // Check channel restriction
    if !has_role(ctx, msg, REQUIRED_ROLE).await && msg.channel_id.get() != config.discord_commands_channel {
        msg.delete(&ctx.http).await?;
        return Ok(());
    }
    
    let collection = db.collection::<UserData>("users");
    let mut cursor = collection.find(None, 
        mongodb::options::FindOptions::builder()
            .sort(doc! { "level": -1, "xp": -1 })
            .limit(10)
            .build()
    ).await?;
    
    let mut embed = CreateEmbed::new()
        .title("🔥 Топ 10 по уровню")
        .color(0x0000FF);
    
    let mut i = 1;
    while cursor.advance().await? {
        let user_data = cursor.deserialize_current().unwrap();
        let user_id: u64 = user_data.user_id.parse().unwrap_or(0);
        let user_name = if let Ok(user) = UserId::new(user_id).to_user(&ctx.http).await {
            user.name
        } else {
            format!("Пользователь {}", user_data.user_id)
        };
        
        embed = embed.field(
            format!("{}. {}", i, user_name),
            format!("Уровень: **{}**\nXP: **{}** / {}", 
                user_data.level, user_data.xp, utils::xp_for_level(user_data.level)),
            false
        );
        i += 1;
    }
    
    embed = embed.footer(CreateEmbedFooter::new("by BOSasha • Shenята | TWITCH"));
    msg.channel_id.send_message(&ctx.http, CreateMessage::new().embed(embed)).await?;
    Ok(())
}

async fn stat_command(ctx: &Context, msg: &Message, args: &str, 
    ddstats: &Arc<DDStatsCache>) -> Result<()> {
    let player_name = if args.is_empty() { "BOSasha" } else { args };
    
    let stats = match ddstats.get_player_stats(player_name).await {
        Ok(s) => s,
        Err(_) => {
            msg.reply(&ctx.http, format!("❌ Игрок {} не найден", player_name)).await?;
            return Ok(());
        }
    };
    
    let flag = utils::get_flag(&stats.favorite_server);
    let partner_info = stats.favorite_partner
        .map(|p| format!("{} {} — {} финишей", flag, p.name, p.finishes))
        .unwrap_or_else(|| "—".to_string());
    
    let embed = CreateEmbed::new()
        .title(format!("{} **{}**", flag, stats.name))
        .color(0x0000FF)
        .field("👥 Любимый партнёр:", partner_info, false)
        .field("🏆 Поинты:", format!("{} — #{}", stats.points, stats.rank), false)
        .field("🕒 Часы за год:", format!("{:.1} ч", stats.hours_played), false)
        .field("🚀 Первый финиш:", stats.first_finish.unwrap_or_else(|| "—".to_string()), false)
        .footer(CreateEmbedFooter::new("by BOSasha • Shenята | TWITCH"));
    
    msg.channel_id.send_message(&ctx.http, CreateMessage::new().embed(embed)).await?;
    Ok(())
}

async fn help_command(ctx: &Context, msg: &Message) -> Result<()> {
    let embed = CreateEmbed::new()
        .title("🧊 BotFRusH | Команды помощи")
        .description(
            "Вот список доступных команд:\n\n\
            🔹 **Рейтинг:**\n\
            `!ранг` — твой уровень и XP\n\
            `!топ` — топ 10 по активности\n\n\
            🎮 **Развлечения:**\n\
            `!сказка` — расскажет тебе сказку на ночь\n\n\
            🌐 **DDnet команды:**\n\
            `!стат <ник>` — получить статистику игрока"
        )
        .color(0x0000FF)
        .footer(CreateEmbedFooter::new("by BOSasha • Shenята | TWITCH"));
    
    msg.channel_id.send_message(&ctx.http, CreateMessage::new().embed(embed)).await?;
    Ok(())
}

async fn fairytale_command(ctx: &Context, msg: &Message) -> Result<()> {
    let tales = utils::load_fairytales("fairytales.json")?;
    if let Some(tale) = tales.get(rand::random::<usize>() % tales.len()) {
        if let Some(story) = tale.get("story").and_then(|s| s.as_str()) {
            msg.reply(&ctx.http, format!("📖 {}", story)).await?;
        }
    }
    Ok(())
}

async fn moder_command(ctx: &Context, msg: &Message, config: &Config) -> Result<()> {
    // Проверка прав
    if !has_role(ctx, msg, REQUIRED_ROLE).await && !has_permission(msg, Permissions::MANAGE_ROLES) {
        return Ok(());
    }
    
    if msg.mentions.is_empty() {
        msg.reply(&ctx.http, "⚠️ Пожалуйста, укажи пользователя через @упоминание.").await?;
        return Ok(());
    }
    
    let target = &msg.mentions[0];
    let guild_id = msg.guild_id.ok_or_else(|| anyhow::anyhow!("Not in guild"))?;
    
    let guild = guild_id.to_partial_guild(&ctx.http).await?;
    let moderator_role = guild.roles.values()
        .find(|r| r.name == MODERATOR_ROLE)
        .ok_or_else(|| anyhow::anyhow!("Moderator role not found"))?;
    
    let mut member = guild.member(&ctx.http, target.id).await?;
    member.add_role(&ctx.http, moderator_role.id).await?;
    
    // Send log
    let log_channel = ChannelId::new(config.discord_log_channel);
    let embed = CreateEmbed::new()
        .title("✅ Роль модератора выдана")
        .description(format!(
            "Модератор: {}\nПользователь: {}\nДата: {}",
            msg.author.mention(),
            target.mention(),
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S")
        ))
        .color(0x00FF00)
        .footer(CreateEmbedFooter::new("by BOSasha • Shenята | TWITCH"));
    
    log_channel.send_message(&ctx.http, CreateMessage::new().embed(embed)).await?;
    
    // Send welcome
    let welcome_channel = ChannelId::new(config.discord_welcome_channel);
    let welcome_embed = CreateEmbed::new()
        .title("🚀 Новый модератор на борту!")
        .description(format!(
            "🎮 Загрузка модератора: {}...\n\
            ✅ Рады видеть тебя в Shenята | TWITCH!\n\
            🛡️ Вперёд, к новым победам и справедливости!",
            target.mention()
        ))
        .color(0x0000FF)
        .thumbnail(target.avatar_url().unwrap_or_default())
        .footer(CreateEmbedFooter::new("by BOSasha • Shenята | TWITCH"));
    
    welcome_channel.send_message(&ctx.http, CreateMessage::new().embed(welcome_embed)).await?;
    
    Ok(())
}

async fn remove_mod_command(ctx: &Context, msg: &Message, config: &Config) -> Result<()> {
    if !has_role(ctx, msg, REQUIRED_ROLE).await && !has_permission(msg, Permissions::MANAGE_ROLES) {
        return Ok(());
    }
    
    if msg.mentions.is_empty() {
        msg.reply(&ctx.http, "⚠️ Пожалуйста, укажи пользователя через @упоминание.").await?;
        return Ok(());
    }
    
    let target = &msg.mentions[0];
    let guild_id = msg.guild_id.ok_or_else(|| anyhow::anyhow!("Not in guild"))?;
    
    let guild = guild_id.to_partial_guild(&ctx.http).await?;
    let moderator_role = guild.roles.values()
        .find(|r| r.name == MODERATOR_ROLE)
        .ok_or_else(|| anyhow::anyhow!("Moderator role not found"))?;
    
    let mut member = guild.member(&ctx.http, target.id).await?;
    member.remove_role(&ctx.http, moderator_role.id).await?;
    
    msg.reply(&ctx.http, format!("✅ Роль модератора снята с {}", target.mention())).await?;
    
    Ok(())
}

async fn set_level_command(ctx: &Context, msg: &Message, args: &str, 
    db: &Database, xp_system: &Arc<XPSystem>) -> Result<()> {
    if !has_role(ctx, msg, REQUIRED_ROLE).await && !has_permission(msg, Permissions::MANAGE_ROLES) {
        return Ok(());
    }
    
    if msg.mentions.is_empty() {
        msg.reply(&ctx.http, "⚠️ Укажи пользователя и уровень: !установить @user <level>").await?;
        return Ok(());
    }
    
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.len() < 2 {
        msg.reply(&ctx.http, "⚠️ Укажи уровень после пользователя").await?;
        return Ok(());
    }
    
    let target = &msg.mentions[0];
    let level: i64 = match parts[1].parse() {
        Ok(l) => l,
        Err(_) => {
            msg.reply(&ctx.http, "⚠️ Неверный формат уровня").await?;
            return Ok(());
        }
    };
    
    let user_id = target.id.to_string();
    let collection = db.collection::<UserData>("users");
    
    let old_data = xp_system.get_user_data(&user_id).await?;
    
    collection.update_one(
        doc! { "_id": &user_id },
        doc! { 
            "$set": { 
                "level": level, 
                "xp": 0,
                "total_xp": level * (level - 1) / 2 * 100 + level * 200
            } 
        },
        mongodb::options::UpdateOptions::builder().upsert(true).build(),
    ).await?;
    
    msg.reply(&ctx.http, format!(
        "✅ Уровень пользователя {} изменён с {} на {}",
        target.mention(), old_data.level, level
    )).await?;
    
    Ok(())
}

async fn hot_command(ctx: &Context, msg: &Message, args: &str) -> Result<()> {
    if !has_role(ctx, msg, REQUIRED_ROLE).await {
        return Ok(());
    }
    
    const HOT_CHANNEL_ID: u64 = 1277679142128713780;
    let hot_channel = ChannelId::new(HOT_CHANNEL_ID);
    
    let mut embed = CreateEmbed::new()
        .description(if args.is_empty() { "🔥" } else { args })
        .color(0x0000FF)
        .footer(CreateEmbedFooter::new("by BOSasha • Shenята | TWITCH"));
    
    if let Some(attachment) = msg.attachments.first() {
        if attachment.content_type.as_ref()
            .map(|ct| ct.starts_with("image/"))
            .unwrap_or(false) {
            embed = embed.image(&attachment.url);
        }
    }
    
    hot_channel.send_message(&ctx.http, CreateMessage::new().embed(embed)).await?;
    msg.react(&ctx.http, ReactionType::Unicode("✅".to_string())).await?;
    
    Ok(())
}

fn has_permission(msg: &Message, permission: Permissions) -> bool {
    msg.member.as_ref()
        .and_then(|m| m.permissions)
        .map(|p| p.contains(permission))
        .unwrap_or(false)
}

// Helper functions
async fn has_role(ctx: &Context, msg: &Message, role_name: &str) -> bool {
    if let Some(member) = &msg.member {
        if let Some(guild_id) = msg.guild_id {
            if let Ok(roles) = guild_id.roles(&ctx.http).await {
                return member.roles.iter()
                    .find(|&&r| {
                        roles.get(&r)
                            .map(|role| role.name == role_name)
                            .unwrap_or(false)
                    })
                    .is_some();
            }
        }
    }
    false
}