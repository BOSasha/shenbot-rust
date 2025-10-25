use anyhow::Result;
use teloxide::prelude::*;
use teloxide::types::{ChatId, MessageId, ParseMode};
use std::time::Duration;
use tokio::time::interval;
use serde_json::Value;

pub struct StreamNotifier {
    bot: Bot,
    chat_id: ChatId,
    thread_id: i32,
    client_id: String,
    client_secret: String,
    channel: String,
    access_token: Option<String>,
    last_message_id: Option<MessageId>,
    is_streaming: bool,
}

impl StreamNotifier {
    pub fn new(
        bot: Bot,
        chat_id: i64,
        thread_id: i32,
        client_id: String,
        client_secret: String,
        channel: String,
    ) -> Self {
        Self {
            bot,
            chat_id: ChatId(chat_id),
            thread_id,
            client_id,
            client_secret,
            channel,
            access_token: None,
            last_message_id: None,
            is_streaming: false,
        }
    }
    
    pub async fn start(&mut self) {
        let mut interval = interval(Duration::from_secs(60));
        
        loop {
            interval.tick().await;
            
            if let Err(e) = self.check_stream().await {
                tracing::error!("Stream check error: {}", e);
            }
        }
    }
    
    async fn get_access_token(&mut self) -> Result<String> {
        if let Some(token) = &self.access_token {
            return Ok(token.clone());
        }
        
        let client = reqwest::Client::new();
        let response = client
            .post("https://id.twitch.tv/oauth2/token")
            .form(&[
                ("client_id", self.client_id.as_str()),
                ("client_secret", self.client_secret.as_str()),
                ("grant_type", "client_credentials"),
            ])
            .send()
            .await?;
        
        let data: Value = response.json().await?;
        let token = data["access_token"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("No access token"))?
            .to_string();
        
        self.access_token = Some(token.clone());
        Ok(token)
    }
    
    async fn check_stream(&mut self) -> Result<()> {
        let token = self.get_access_token().await?;
        
        let client = reqwest::Client::new();
        let url = format!("https://api.twitch.tv/helix/streams?user_login={}", self.channel);
        
        let response = client
            .get(&url)
            .header("Client-ID", &self.client_id)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await?;
        
        let data: Value = response.json().await?;
        
        if let Some(streams) = data["data"].as_array() {
            if let Some(stream) = streams.first() {
                // Stream is live
                let title = stream["title"].as_str().unwrap_or("Без названия");
                let viewer_count = stream["viewer_count"].as_i64().unwrap_or(0);
                let game_name = stream["game_name"].as_str().unwrap_or("Не указана");
                
                let text = format!(
                    "🎮 <b>Стрим начался!</b>\n\n\
                    👾 <b>Игра:</b> {}\n\
                    👥 <b>Зрителей:</b> {}\n\
                    📄 <b>Название:</b> {}\n\
                    🕒 Обновлено: {}\n\n\
                    💥 <a href='https://www.twitch.tv/{}'>Перейти на стрим</a>",
                    game_name,
                    viewer_count,
                    title,
                    chrono::Local::now().format("%H:%M:%S"),
                    self.channel
                );
                
                if !self.is_streaming {
                    // Send new message
                    self.is_streaming = true;
                    let msg = self.bot
                        .send_message(self.chat_id, text)
                        .message_thread_id(self.thread_id)
                        .parse_mode(ParseMode::Html)
                        .disable_web_page_preview(false)
                        .await?;
                    self.last_message_id = Some(msg.id);
                } else if let Some(msg_id) = self.last_message_id {
                    // Update existing message
                    let _ = self.bot
                        .edit_message_text(self.chat_id, msg_id, text)
                        .parse_mode(ParseMode::Html)
                        .disable_web_page_preview(false)
                        .await;
                }
            } else if self.is_streaming {
                // Stream ended
                self.is_streaming = false;
                if let Some(msg_id) = self.last_message_id {
                    let _ = self.bot
                        .edit_message_text(self.chat_id, msg_id, "❌ Стрим завершён.")
                        .parse_mode(ParseMode::Html)
                        .await;
                }
                self.last_message_id = None;
            }
        }
        
        Ok(())
    }
}