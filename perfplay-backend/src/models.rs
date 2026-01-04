use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct User {
    pub id: String,
    pub username: String,
    pub password: String,
    pub wins: i32,
    pub losses: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPublic {
    pub id: String,
    pub username: String,
    pub wins: i32,
    pub losses: i32,
}

impl From<User> for UserPublic {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            wins: user.wins,
            losses: user.losses,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserAuth {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientMessage {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub payload: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerMessage {
    #[serde(rename = "type")]
    pub msg_type: String,
    pub payload: Option<serde_json::Value>,
}

impl ServerMessage {
    pub fn new(msg_type: &str, payload: Option<serde_json::Value>) -> Self {
        Self {
            msg_type: msg_type.to_string(),
            payload,
        }
    }
    
    pub fn error(msg: &str) -> Self {
        Self::new("error", Some(serde_json::json!({ "message": msg })))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub id: String,
    pub host: String,
    pub guest: Option<String>,
    pub board: [Option<String>; 9], 
    pub turn: String,               
    pub status: String,             
    pub winner: Option<String>,
}

impl Room {
    pub fn new(host_id: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string().split_at(8).0.to_string(),
            host: host_id,
            guest: None,
            board: Default::default(), // Fixes the Copy trait error
            turn: "X".to_string(),
            status: "waiting".to_string(),
            winner: None,
        }
    }
}