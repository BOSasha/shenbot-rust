use serenity::async_trait;
use serenity::model::prelude::*;
use serenity::model::gateway::ActivityType;
use serenity::prelude::*;
use mongodb::Database;
use std::sync::Arc;
use tracing::{info, error};
use std::collections::HashMap;
use parking_lot::RwLock;
use std::time::{SystemTime, Duration};

use crate::config::Config;
use crate::common::ddstats::DDStatsCache;
use super::xp_system::XPSystem;
use super::commands;

pub struct Handler {
    config: Config,
    db: Database,
    ddstats: Arc<DDStatsCache>,
    xp_system: Arc<XPSystem>,
    last_message_times: Arc<RwLock<HashMap<UserId, SystemTime>>>,
}

impl Handler {
    pub fn new(config: Config, db: Database) -> Self {
        Self {
            config,
            db: db.clone(),
            ddstats: Arc::new(DDStatsCache::new()),
            xp_system: Arc::new(XPSystem::new(db)),
            last_message_times: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    /// Check if user is on cooldown for XP
    fn check_cooldown(&self, user_id: UserId) -> bool {
        let now = SystemTime::now();
        let mut times = self.last_message_times.write();
        
        if let Some(&last_time) = times.get(&user_id) {
            if now.duration_since(last_time).unwrap_or(Duration::MAX) < Duration::from_secs(15) {
                return false;
            }
        }
        
        times.insert(user_id, now);
        true
    }
}

#[async_trait]
impl EventHandler for Handler {
    async fn ready(&self, ctx: Context, ready: Ready) {
        info!("Discord bot {} is connected!", ready.user.name);
        
        // Set bot activity
        // Create game activity without any extras
        ctx.set_activity(None);
        ctx.set_activity(None);
    }
    
    async fn message(&self, ctx: Context, msg: Message) {
        // Ignore bot messages
        if msg.author.bot {
            return;
        }
        
        // React to attachments with random emoji
        if !msg.attachments.is_empty() {
            let emojis = ["😂", "🤣", "🔥", "👍", "💀", "🤡", "🥶", "😎", "✨", "🥵"];
            if let Some(emoji) = emojis.get(rand::random::<usize>() % emojis.len()) {
                let _ = msg.react(&ctx.http, ReactionType::Unicode(emoji.to_string())).await;
            }
        }
        
        // Process XP if not on cooldown
        if self.check_cooldown(msg.author.id) {
            match self.xp_system.add_xp(&msg, &ctx).await {
                Ok(Some(level)) => {
                    let response = format!("🎉 {}, ты поднялся на **{}** уровень!", 
                        msg.author.mention(), level);
                    let _ = msg.channel_id.say(&ctx.http, response).await;
                }
                Ok(None) => {}
                Err(e) => error!("XP system error: {}", e),
            }
        }
        
        // Handle commands
        if msg.content.starts_with('!') {
            if let Err(e) = commands::handle_command(&ctx, &msg, &self.config, 
                &self.db, &self.ddstats, &self.xp_system).await {
                error!("Command error: {}", e);
            }
        }
    }
}