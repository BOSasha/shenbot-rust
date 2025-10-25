use anyhow::{Context, Result};
use reqwest::Client;
use serde_json::Value;
use std::time::{Duration, SystemTime};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

use crate::common::types::{DDNetPlayerStats, FavoritePartner, MapInfo};
use crate::errors::BotError;

pub struct DDStatsCache {
    client: Client,
    cache: Arc<RwLock<HashMap<String, (Value, SystemTime)>>>,
    cache_duration: Duration,
}

impl DDStatsCache {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .expect("Failed to create HTTP client"),
            cache: Arc::new(RwLock::new(HashMap::new())),
            cache_duration: Duration::from_secs(300),
        }
    }
    
    /// Get player statistics from DDStats API
    pub async fn get_player_stats(&self, player: &str) -> Result<DDNetPlayerStats> {
        let data = self.fetch_player_data(player).await?;
        
        let profile = data.get("profile")
            .ok_or_else(|| BotError::InvalidInput("No profile data".to_string()))?;
        
        let general = data.get("general_activity").and_then(|v| v.as_object());
        
        let name = profile.get("name")
            .and_then(|v| v.as_str())
            .unwrap_or(player)
            .to_string();
        
        let points = profile.get("points")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        
        let rank = profile.get("rank")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        
        let hours_played = general
            .and_then(|g| g.get("total_seconds_played"))
            .and_then(|v| v.as_f64())
            .map(|s| s / 3600.0)
            .unwrap_or(0.0);
        
        let first_finish = data.get("first_finish")
            .and_then(|f| f.get("timestamp"))
            .and_then(|t| t.as_i64())
            .map(|ts| {
                chrono::NaiveDateTime::from_timestamp_opt(ts, 0)
                    .map(|dt| dt.format("%Y-%m-%d").to_string())
                    .unwrap_or_default()
            });
        
        let favorite_partner = data.get("favorite_partners")
            .and_then(|v| v.as_array())
            .and_then(|arr| arr.first())
            .map(|p| FavoritePartner {
                name: p.get("name").and_then(|v| v.as_str()).unwrap_or("—").to_string(),
                finishes: p.get("finishes").and_then(|v| v.as_i64()).unwrap_or(0),
            });
        
        let favorite_server = data.get("favorite_server")
            .and_then(|s| s.get("server"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        
        Ok(DDNetPlayerStats {
            name,
            points,
            rank,
            hours_played,
            first_finish,
            favorite_partner,
            favorite_server,
        })
    }
    
    /// Fetch raw player data with caching
    async fn fetch_player_data(&self, player: &str) -> Result<Value> {
        let now = SystemTime::now();
        
        // Check cache
        {
            let cache = self.cache.read();
            if let Some((data, timestamp)) = cache.get(player) {
                if now.duration_since(*timestamp).unwrap_or(Duration::MAX) < self.cache_duration {
                    return Ok(data.clone());
                }
            }
        }
        
        // Fetch from API
        let url = format!("https://ddstats.tw/player/json?player={}", 
            urlencoding::encode(player));
        
        let response = self.client
            .get(&url)
            .send()
            .await
            .context("Failed to fetch player data")?;
        
        let data: Value = response
            .json()
            .await
            .context("Failed to parse player data")?;
        
        // Update cache
        {
            let mut cache = self.cache.write();
            cache.insert(player.to_string(), (data.clone(), now));
        }
        
        Ok(data)
    }
    
    /// Get player's current map
    pub async fn get_player_map(&self, nickname: &str) -> Result<MapInfo> {
        let url = "https://master1.ddnet.tw/ddnet/15/servers.json";
        
        let servers: Value = self.client
            .get(url)
            .timeout(Duration::from_secs(5))
            .send()
            .await?
            .json()
            .await?;
        
        let servers_array = servers.get("servers")
            .and_then(|v| v.as_array())
            .ok_or_else(|| BotError::InvalidInput("Invalid servers data".to_string()))?;
        
        for server in servers_array {
            let info = server.get("info").and_then(|v| v.as_object());
            if let Some(info) = info {
                let clients = info.get("clients").and_then(|v| v.as_array());
                if let Some(clients) = clients {
                    for client in clients {
                        if client.get("name").and_then(|v| v.as_str()) == Some(nickname) {
                            let map_name = info.get("map")
                                .and_then(|m| m.get("name"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("Unknown");
                            
                            let server_name = info.get("name")
                                .and_then(|v| v.as_str())
                                .unwrap_or("Unknown")
                                .to_string();
                            
                            let ip = server.get("addresses")
                                .and_then(|v| v.as_array())
                                .and_then(|arr| arr.first())
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .replace("tw-0.6+udp://", "");
                            
                            // Fetch map details
                            let map_url = format!("https://ddnet.org/maps/?json={}", 
                                urlencoding::encode(map_name));
                            
                            let map_data: Value = self.client
                                .get(&map_url)
                                .timeout(Duration::from_secs(5))
                                .send()
                                .await?
                                .json()
                                .await?;
                            
                            return Ok(MapInfo {
                                name: map_name.to_string(),
                                points: map_data.get("points").and_then(|v| v.as_i64()).unwrap_or(0),
                                map_type: map_data.get("type").and_then(|v| v.as_str()).unwrap_or("Unknown").to_string(),
                                difficulty: map_data.get("difficulty").and_then(|v| v.as_i64()).unwrap_or(0) as i32,
                                server: server_name,
                                ip,
                            });
                        }
                    }
                }
            }
        }
        
        Err(BotError::InvalidInput(format!("Player {} not found on servers", nickname)).into())
    }
}

impl Default for DDStatsCache {
    fn default() -> Self {
        Self::new()
    }
}