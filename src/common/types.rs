use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserData {
    #[serde(rename = "_id")]
    pub user_id: String,
    pub xp: i64,
    pub level: i64,
    pub last_message_day: String,
}

#[derive(Debug, Clone)]
pub struct DDNetPlayerStats {
    pub name: String,
    pub points: i64,
    pub rank: i64,
    pub hours_played: f64,
    pub first_finish: Option<String>,
    pub favorite_partner: Option<FavoritePartner>,
    pub favorite_server: String,
}

#[derive(Debug, Clone)]
pub struct FavoritePartner {
    pub name: String,
    pub finishes: i64,
}

#[derive(Debug, Clone)]
pub struct MapInfo {
    pub name: String,
    pub points: i64,
    pub map_type: String,
    pub difficulty: i32,
    pub server: String,
    pub ip: String,
}

pub const LEVEL_ROLES: [(i64, &str); 3] = [
    (10, "🟥 Паралелепипед"),
    (15, "👾 Полупок"),
    (20, "✨ VIP"),
];

pub const FLAGS: [(&str, &str); 14] = [
    ("RUS", "🇷🇺"),
    ("GER", "🇩🇪"),
    ("POL", "🇵🇱"),
    ("USA", "🇺🇸"),
    ("KOR", "🇰🇷"),
    ("BRA", "🇧🇷"),
    ("CHN", "🇨🇳"),
    ("JPN", "🇯🇵"),
    ("FRA", "🇫🇷"),
    ("ESP", "🇪🇸"),
    ("UKR", "🇺🇦"),
    ("CAN", "🇨🇦"),
    ("ITA", "🇮🇹"),
    ("GBR", "🇬🇧"),
];