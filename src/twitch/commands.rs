use twitch_irc::message::PrivmsgMessage;
use twitch_irc::TwitchIRCClient;
use twitch_irc::SecureTCPTransport;
use std::sync::OnceLock;

use crate::common::ddstats::DDStatsCache;

static DDSTATS: OnceLock<DDStatsCache> = OnceLock::new();

fn get_ddstats() -> &'static DDStatsCache {
    DDSTATS.get_or_init(|| DDStatsCache::new())
}

pub async fn handle_command<L: twitch_irc::login::LoginCredentials>(
    client: &TwitchIRCClient<SecureTCPTransport, L>,
    msg: &PrivmsgMessage,
    channel: &str,
) {
    let parts: Vec<&str> = msg.message_text.splitn(2, ' ').collect();
    let command = parts[0].trim_start_matches('!').to_lowercase();
    let args = parts.get(1).unwrap_or(&"").trim();
    
    match command.as_str() {
        "pts" | "птс" => pts_command(client, msg, channel, args).await,
        "map" | "мап" => map_command(client, msg, channel, args).await,
        "help" | "помощь" => help_command(client, channel).await,
        _ => {}
    }
}

async fn pts_command<L: twitch_irc::login::LoginCredentials>(
    client: &TwitchIRCClient<SecureTCPTransport, L>,
    msg: &PrivmsgMessage,
    channel: &str,
    args: &str,
) {
    let player = if args.is_empty() { "BOSasha" } else { args };
    let ddstats = get_ddstats();
    
    match ddstats.get_player_stats(player).await {
        Ok(stats) => {
            let response = format!("{}: {} птс, {:.1} часов", 
                stats.name, stats.points, stats.hours_played);
            let _ = client.say(channel.to_string(), response).await;
        }
        Err(_) => {
            let response = format!("{}: Игрок {} не найден", msg.sender.name, player);
            let _ = client.say(channel.to_string(), response).await;
        }
    }
}

async fn map_command<L: twitch_irc::login::LoginCredentials>(
    client: &TwitchIRCClient<SecureTCPTransport, L>,
    msg: &PrivmsgMessage,
    channel: &str,
    args: &str,
) {
    let player = if args.is_empty() { "BOSasha" } else { args };
    let ddstats = get_ddstats();
    
    match ddstats.get_player_map(player).await {
        Ok(map_info) => {
            let stars = "★".repeat(map_info.difficulty as usize);
            let response = format!(
                "Карта: {}. Поинты: {}. Тип: {}. Сложность: {}. Сервер: {}",
                map_info.name, map_info.points, map_info.map_type, 
                if stars.is_empty() { "—" } else { &stars },
                map_info.server
            );
            let _ = client.say(channel.to_string(), response).await;
        }
        Err(_) => {
            let response = format!("{}: Игрок {} не найден на серверах", 
                msg.sender.name, player);
            let _ = client.say(channel.to_string(), response).await;
        }
    }
}

async fn help_command<L: twitch_irc::login::LoginCredentials>(
    client: &TwitchIRCClient<SecureTCPTransport, L>,
    channel: &str,
) {
    let response = "Команды: !pts <ник> !map <ник> !help";
    let _ = client.say(channel.to_string(), response.to_string()).await;
}