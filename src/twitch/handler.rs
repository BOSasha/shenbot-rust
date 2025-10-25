use twitch_irc::message::ServerMessage;
use twitch_irc::TwitchIRCClient;
use twitch_irc::SecureTCPTransport;
use std::sync::Arc;
use tracing::{info, warn};

use super::commands;
use super::moderation;

pub async fn handle_message<L: twitch_irc::login::LoginCredentials>(
    client: &TwitchIRCClient<SecureTCPTransport, L>,
    message: ServerMessage,
    channel: &str,
    banned_words: &Arc<Vec<String>>,
) {
    match message {
        ServerMessage::Privmsg(msg) => {
            info!("[{}] {}: {}", channel, msg.sender.name, msg.message_text);
            
            // Check for banned words (moderators exempt)
            if !msg.badges.iter().any(|b| b.name == "moderator" || b.name == "broadcaster") {
                if moderation::check_banned_words(&msg.message_text, banned_words) {
                    let timeout_cmd = format!("/timeout {} 300 Использование запрещённых слов", 
                        msg.sender.name);
                    let _ = client.say(channel.to_string(), timeout_cmd).await;
                    warn!("Timed out {} for banned word", msg.sender.name);
                    return;
                }
            }
            
            // Handle commands
            if msg.message_text.starts_with('!') {
                commands::handle_command(client, &msg, channel).await;
            }
        }
        ServerMessage::UserNotice(notice) => {
            // Handle subscriptions, raids, etc.
            let msg_id = notice.event_id;
            match msg_id.as_str() {
                "sub" | "resub" | "subgift" => {
                    let response = format!("Спасибо за подписку {}! ❤️", 
                        notice.sender.name);
                    let _ = client.say(channel.to_string(), response).await;
                }
                "raid" => {
                    let response = "🎉 Спасибо за рейд! Добро пожаловать!";
                    let _ = client.say(channel.to_string(), response.to_string()).await;
                }
                _ => {}
            }
        }
        _ => {}
    }
}