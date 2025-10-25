use anyhow::Result;
use mongodb::Database;
use mongodb::bson::doc;
use serenity::model::prelude::*;
use serenity::prelude::*;
use chrono::Utc;

use crate::common::types::{UserData, LEVEL_ROLES};
use crate::common::utils;

pub struct XPSystem {
    db: Database,
}

impl XPSystem {
    pub fn new(db: Database) -> Self {
        Self { db }
    }
    
    /// Add XP to user based on message
    pub async fn add_xp(&self, msg: &Message, ctx: &Context) -> Result<Option<i64>> {
        let user_id = msg.author.id.to_string();
        let collection = self.db.collection::<UserData>("users");
        
        // Calculate XP based on message length
        let base_xp = 2i64;
        let bonus_xp = (msg.content.len() / 10) as i64;
        let total_xp = std::cmp::min(base_xp + bonus_xp, 10);
        
        // Get or create user data
        let mut user_data = match collection.find_one(doc! { "_id": &user_id }, None).await? {
            Some(data) => data,
            None => {
                let new_user = UserData {
                    user_id: user_id.clone(),
                    xp: 0,
                    level: 0,
                    last_message_day: Utc::now().format("%Y-%m-%d").to_string(),
                };
                collection.insert_one(&new_user, None).await?;
                new_user
            }
        };
        
        // Add XP
        user_data.xp += total_xp;
        let xp_needed = utils::xp_for_level(user_data.level);
        
        // Check for level up
        let leveled_up = if user_data.xp >= xp_needed {
            user_data.level += 1;
            user_data.xp -= xp_needed;
            
            // Update roles
            if let Some(guild_id) = msg.guild_id {
                self.update_level_roles(ctx, guild_id, msg.author.id, user_data.level).await?;
            }
            
            true
        } else {
            false
        };
        
        // Update database
        collection.update_one(
            doc! { "_id": &user_id },
            doc! { "$set": { "xp": user_data.xp, "level": user_data.level } },
            None,
        ).await?;
        
        Ok(if leveled_up { Some(user_data.level) } else { None })
    }
    
    /// Get user data
    pub async fn get_user_data(&self, user_id: &str) -> Result<UserData> {
        let collection = self.db.collection::<UserData>("users");
        
        match collection.find_one(doc! { "_id": user_id }, None).await? {
            Some(data) => Ok(data),
            None => Ok(UserData {
                user_id: user_id.to_string(),
                xp: 0,
                level: 0,
                last_message_day: Utc::now().format("%Y-%m-%d").to_string(),
            }),
        }
    }
    
    /// Update user's level roles
    async fn update_level_roles(&self, ctx: &Context, guild_id: GuildId, 
        user_id: UserId, level: i64) -> Result<()> {
        let guild = match guild_id.to_partial_guild(&ctx.http).await {
            Ok(g) => g,
            Err(_) => return Ok(()),
        };
        
        let mut member = match guild.member(&ctx.http, user_id).await {
            Ok(m) => m,
            Err(_) => return Ok(()),
        };
        
        // Remove old level roles
        for (_, role_name) in &LEVEL_ROLES {
            if let Some(role) = guild.roles.values()
                .find(|r| r.name == *role_name) {
                let _ = member.remove_role(&ctx.http, role.id).await;
            }
        }
        
        // Add new level role
        if let Some((_, role_name)) = LEVEL_ROLES.iter()
            .rev()
            .find(|(required_level, _)| level >= *required_level) {
            if let Some(role) = guild.roles.values()
                .find(|r| r.name == *role_name) {
                let _ = member.add_role(&ctx.http, role.id).await;
            }
        }
        
        Ok(())
    }
}