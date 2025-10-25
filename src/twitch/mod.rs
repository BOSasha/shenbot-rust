pub mod handler;
pub mod commands;
pub mod moderation;

use anyhow::Result;
use twitch_irc::ClientConfig;
use twitch_irc::SecureTCPTransport;
use twitch_irc::TwitchIRCClient;
use twitch_irc::login::StaticLoginCredentials;
use std::sync::Arc;

use crate::config::Config;
use crate::common::utils;

pub async fn run(config: Config) -> Result<()> {
    let banned_words = Arc::new(utils::load_banned_words("banwords.txt")?);
    
    // Create two bot instances for different channels
    let credentials1 = StaticLoginCredentials::new(
        "botfrush".to_string(),
        Some(config.twitch_bot_token.clone())
    );
    
    let config1 = ClientConfig::new_simple(credentials1);
    let (mut incoming1, client1) = TwitchIRCClient::<SecureTCPTransport, _>::new(config1);
    
    let channel1 = config.twitch_channel_1.clone();
    let banned_words1 = Arc::clone(&banned_words);
    
    // Start first bot
    let handle1 = tokio::spawn(async move {
        client1.join(channel1.clone()).unwrap();
        
        while let Some(message) = incoming1.recv().await {
            handler::handle_message(&client1, message, &channel1, &banned_words1).await;
        }
    });
    
    // Similar setup for second channel
    let credentials2 = StaticLoginCredentials::new(
        "botfrush".to_string(),
        Some(config.twitch_bot_token.clone())
    );
    
    let config2 = ClientConfig::new_simple(credentials2);
    let (mut incoming2, client2) = TwitchIRCClient::<SecureTCPTransport, _>::new(config2);
    
    let channel2 = config.twitch_channel_2.clone();
    let banned_words2 = Arc::clone(&banned_words);
    
    // Start second bot
    let handle2 = tokio::spawn(async move {
        client2.join(channel2.clone()).unwrap();
        
        while let Some(message) = incoming2.recv().await {
            handler::handle_message(&client2, message, &channel2, &banned_words2).await;
        }
    });
    
    let _ = tokio::try_join!(handle1, handle2)?;
    Ok(())
}