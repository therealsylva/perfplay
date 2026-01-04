use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
};
use futures::{sink::SinkExt, stream::StreamExt};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::broadcast;

use crate::{
    db::Database,
    game_logic::apply_move,
    models::{ClientMessage, Room, ServerMessage, UserAuth, UserPublic},
};

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub rooms: Arc<Mutex<HashMap<String, Room>>>,
    pub user_sockets: Arc<Mutex<HashMap<String, broadcast::Sender<String>>>>,
    pub active_sessions: Arc<Mutex<HashMap<String, String>>>,
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();

    let (tx, _rx) = broadcast::channel(100);
    let session_id = uuid::Uuid::new_v4().to_string();
    let mut user_id: Option<String> = None;

    {
        let mut sockets = state.user_sockets.lock().unwrap();
        sockets.insert(session_id.clone(), tx.clone());
    }

    let rx_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            match msg {
                Message::Text(text) => {
                    if let Ok(client_msg) = serde_json::from_str::<ClientMessage>(&text) {
                        if let Some(new_uid) = handle_message(client_msg, session_id.clone(), &user_id, state.clone()).await {
                            if let Some(current_user) = &user_id {
                                if current_user != &new_uid {
                                    let mut sessions = state.active_sessions.lock().unwrap();
                                    sessions.remove(current_user);
                                }
                            }
                            user_id = Some(new_uid);
                        }
                    }
                }
                Message::Close(_) => break,
                _ => {}
            }
        }

        cleanup_session(session_id, user_id, state).await;
    });

    let mut rx = tx.subscribe();
    let tx_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg)).await.is_err() {
                break;
            }
        }
    });

    tokio::select! {
        _ = rx_task => {},
        _ = tx_task => {},
    }
}

async fn cleanup_session(session_id: String, user_id: Option<String>, state: AppState) {
    let mut sockets = state.user_sockets.lock().unwrap();
    sockets.remove(&session_id);
    drop(sockets);

    if let Some(uid) = user_id {
        let mut sessions = state.active_sessions.lock().unwrap();
        if sessions.get(&uid) == Some(&session_id) {
            sessions.remove(&uid);
        }
        drop(sessions);

        let mut rooms = state.rooms.lock().unwrap();
        rooms.retain(|_, room| {
            if room.host == uid {
                false
            } else {
                if let Some(guest) = &room.guest {
                    if guest == &uid {
                        room.guest = None;
                        room.status = "waiting".to_string();
                    }
                }
                true
            }
        });
    }
}

async fn handle_message(
    msg: ClientMessage,
    session_id: String,
    user_id: &Option<String>,
    state: AppState,
) -> Option<String> {
    match msg.msg_type.as_str() {
        "register" => {
            if let Some(payload) = msg.payload {
                if let Ok(auth) = serde_json::from_value::<UserAuth>(payload) {
                    return match state.db.create_user(&auth).await {
                        Ok(user) => {
                            let user_id = user.id.clone();
                            match authenticate_user(user_id.clone(), session_id.clone(), &state).await {
                                Ok(()) => {
                                    let public_user: UserPublic = user.into();
                                    let response = ServerMessage::new("registered", Some(serde_json::to_value(&public_user).unwrap()));
                                    broadcast_to_user(&user_id, &response, &state).await;
                                    Some(user_id)
                                }
                                Err(msg) => {
                                    broadcast_to_session(&session_id, &msg, &state).await;
                                    None
                                }
                            }
                        }
                        Err(e) => {
                            let response = ServerMessage::error(&e.to_string());
                            broadcast_to_session(&session_id, &response, &state).await;
                            None
                        }
                    }
                }
            }
            None
        }
        "login" => {
            if let Some(payload) = msg.payload {
                if let Ok(auth) = serde_json::from_value::<UserAuth>(payload) {
                    return match state.db.verify_user(&auth).await {
                        Ok(Some(user)) => {
                            let user_id = user.id.clone();
                            match authenticate_user(user_id.clone(), session_id.clone(), &state).await {
                                Ok(()) => {
                                    let public_user: UserPublic = user.into();
                                    let response = ServerMessage::new("logged_in", Some(serde_json::to_value(&public_user).unwrap()));
                                    broadcast_to_user(&user_id, &response, &state).await;
                                    Some(user_id)
                                }
                                Err(msg) => {
                                    broadcast_to_session(&session_id, &msg, &state).await;
                                    None
                                }
                            }
                        }
                        Ok(None) => {
                            let response = ServerMessage::error("Invalid username or password");
                            broadcast_to_session(&session_id, &response, &state).await;
                            None
                        }
                        Err(e) => {
                            let response = ServerMessage::error(&e.to_string());
                            broadcast_to_session(&session_id, &response, &state).await;
                            None
                        }
                    }
                }
            }
            None
        }
        "create_room" => {
            if let Some(uid) = user_id {
                let room_id = {
                    let mut rooms = state.rooms.lock().unwrap();
                    let room = Room::new(uid.clone());
                    let id = room.id.clone();
                    rooms.insert(id.clone(), room);
                    id
                };

                let response = ServerMessage::new("room_created", Some(serde_json::json!({ "room_id": room_id })));
                broadcast_to_user(uid, &response, &state).await;
            }
            None
        }
        "join_room" => {
            if let Some(uid) = user_id {
                if let Some(payload) = msg.payload {
                    if let Some(room_id) = payload.get("room_id").and_then(|v| v.as_str()) {
                        let join_result = {
                            let mut rooms = state.rooms.lock().unwrap();
                            if let Some(room) = rooms.get_mut(room_id) {
                                if room.guest.is_none() && room.host != *uid {
                                    room.guest = Some(uid.clone());
                                    room.status = "playing".to_string();
                                    let host = room.host.clone();
                                    let json = serde_json::to_value(&*room).unwrap();
                                    Ok((host, json))
                                } else {
                                    Err("Room full or you are host".to_string())
                                }
                            } else {
                                Err("Room not found".to_string())
                            }
                        };

                        match join_result {
                            Ok((host_id, room_json)) => {
                                let msg = ServerMessage::new("game_start", Some(room_json));
                                broadcast_to_user(&host_id, &msg, &state).await;
                                broadcast_to_user(uid, &msg, &state).await;
                            }
                            Err(err_msg) => {
                                let err = ServerMessage::error(&err_msg);
                                broadcast_to_user(uid, &err, &state).await;
                            }
                        }
                    }
                }
            }
            None
        }
        "make_move" => {
            if let Some(uid) = user_id {
                if let Some(payload) = msg.payload {
                    let room_id = payload.get("room_id").and_then(|v| v.as_str()).unwrap();
                    let index = payload.get("index").and_then(|v| v.as_u64()).unwrap() as usize;

                    let move_result = {
                        let mut rooms = state.rooms.lock().unwrap();
                        if let Some(room) = rooms.get_mut(room_id) {
                            let symbol = if room.host == *uid { "X" } else { "O" };

                            match apply_move(room, index, symbol.to_string()) {
                                Ok(()) => {
                                    let host = room.host.clone();
                                    let guest = room.guest.clone();
                                    let room_json = serde_json::to_value(&*room).unwrap();

                                    let (w_id, l_id) = if room.status == "finished" {
                                        if let Some(winner_sym) = &room.winner {
                                            let w = if winner_sym == "X" { &room.host } else { room.guest.as_ref().unwrap() };
                                            let l = if winner_sym == "X" { room.guest.as_ref().unwrap() } else { &room.host };
                                            (Some(w.clone()), Some(l.clone()))
                                        } else {
                                            (None, None)
                                        }
                                    } else {
                                        (None, None)
                                    };

                                    Ok((host, guest, room_json, w_id, l_id))
                                }
                                Err(e) => Err(e)
                            }
                        } else {
                            Err("Room not found")
                        }
                    };

                    match move_result {
                        Ok((host, guest, room_json, winner_id, loser_id)) => {
                            if let (Some(w), Some(l)) = (winner_id, loser_id) {
                                let _ = state.db.record_win(&w).await;
                                let _ = state.db.record_loss(&l).await;
                            }

                            let update_msg = ServerMessage::new("game_update", Some(room_json));
                            broadcast_to_user(&host, &update_msg, &state).await;
                            if let Some(g) = guest {
                                broadcast_to_user(&g, &update_msg, &state).await;
                            }
                        }
                        Err(err_msg) => {
                            let err = ServerMessage::error(err_msg);
                            broadcast_to_user(uid, &err, &state).await;
                        }
                    }
                }
            }
            None
        }
        _ => None
    }
}

async fn authenticate_user(user_id: String, session_id: String, state: &AppState) -> Result<(), ServerMessage> {
    let mut sessions = state.active_sessions.lock().unwrap();

    if let Some(existing_session) = sessions.get(&user_id) {
        if existing_session != &session_id {
            return Err(ServerMessage::error("User already logged in elsewhere"));
        }
    }

    let session_clone = session_id.clone();
    sessions.insert(user_id.clone(), session_id);
    drop(sessions);

    {
        let mut sockets = state.user_sockets.lock().unwrap();
        if let Some(tx) = sockets.remove(&session_clone) {
            sockets.insert(user_id.clone(), tx);
        }
    }

    Ok(())
}

async fn broadcast_to_user(user_id: &str, msg: &ServerMessage, state: &AppState) {
    let sockets = state.user_sockets.lock().unwrap();
    if let Some(tx) = sockets.get(user_id) {
        let _ = tx.send(serde_json::to_string(msg).unwrap());
    }
}

async fn broadcast_to_session(session_id: &str, msg: &ServerMessage, state: &AppState) {
    let sockets = state.user_sockets.lock().unwrap();
    if let Some(tx) = sockets.get(session_id) {
        let _ = tx.send(serde_json::to_string(msg).unwrap());
    }
}
