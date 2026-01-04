use axum::{
    
    extract::State,
    routing::get, 
    Json, Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};

mod db;
mod game_logic;
mod models;
mod ws;

use db::Database;
use ws::{AppState, ws_handler};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().init();

    let db = Database::new("perfplay.db").await?;

    let state = AppState {
        db,
        rooms: Arc::new(std::sync::Mutex::new(std::collections::HashMap::new())),
        user_sockets: Arc::new(std::sync::Mutex::new(std::collections::HashMap::new())),
        active_sessions: Arc::new(std::sync::Mutex::new(std::collections::HashMap::new())),
    };

    let app = Router::new()
        .route("/ws", get(ws_handler))
        .route("/api/stats/:username", get(get_user_stats))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("PerfPlay Backend listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn get_user_stats(
    State(state): State<AppState>,
    axum::extract::Path(username): axum::extract::Path<String>,
) -> Json<serde_json::Value> {
    match state.db.get_user_stats(&username).await {
        Ok(Some(user)) => Json(serde_json::to_value(user).unwrap()),
        Ok(None) => Json(serde_json::json!({ "error": "User not found" })),
        Err(_) => Json(serde_json::json!({ "error": "Database error" })),
    }
}