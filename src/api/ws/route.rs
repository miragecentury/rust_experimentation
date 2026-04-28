use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Query, State};
use axum::http::header::{AUTHORIZATION, COOKIE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use futures::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::api::ws::protocol::{WsClientCommand, WsServerEvent};
use crate::domain::room_events::RoomEvent;
use crate::infrastructure::valkey::RoomEventPublisher;
use crate::infrastructure::ws_hub::WsHub;
use crate::security::jwt::{jwt_from_cookie_header, JwtError, JwtValidator, AUTH_COOKIE_NAME};
use crate::usecases::rooms::join::JoinRoomRequest;
use crate::usecases::rooms::post_message::PostRoomMessageRequest;
use crate::usecases::rooms::{JoinRoomUseCaseBuilder, PostRoomMessageUseCaseBuilder};

#[derive(Clone)]
pub struct WsApiState {
    pub jwt_validator: Arc<JwtValidator>,
    pub ws_hub: WsHub,
    pub join_use_case_builder: JoinRoomUseCaseBuilder,
    pub post_message_use_case_builder: PostRoomMessageUseCaseBuilder,
    pub event_publisher: Arc<dyn RoomEventPublisher>,
}

#[derive(Debug, serde::Deserialize)]
struct WsAuthQuery {
    token: Option<String>,
}

pub fn routes(state: WsApiState) -> Router {
    Router::new().route("/", get(upgrade_ws)).with_state(state)
}

async fn upgrade_ws(
    State(state): State<WsApiState>,
    headers: HeaderMap,
    Query(query): Query<WsAuthQuery>,
    ws: WebSocketUpgrade,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user_id = authorize(&state, &headers, query.token.as_deref())?;
    Ok(ws.on_upgrade(move |socket| handle_socket(socket, state, user_id)))
}

fn authorize(
    state: &WsApiState,
    headers: &HeaderMap,
    query_token: Option<&str>,
) -> Result<Uuid, (StatusCode, String)> {
    if let Some(cookie_header) = headers.get(COOKIE).and_then(|v| v.to_str().ok()) {
        if let Some(token) = jwt_from_cookie_header(cookie_header, AUTH_COOKIE_NAME) {
            return state.jwt_validator.validate_token(token).map_err(map_jwt_error);
        }
    }

    let authorization = headers.get(AUTHORIZATION).and_then(|v| v.to_str().ok());
    let query_bearer = query_token.map(|token| format!("Bearer {token}"));
    let bearer = authorization.or(query_bearer.as_deref());
    state
        .jwt_validator
        .validate_bearer(bearer)
        .map_err(map_jwt_error)
}

fn map_jwt_error(error: JwtError) -> (StatusCode, String) {
    match error {
        JwtError::MissingToken => (StatusCode::UNAUTHORIZED, "missing auth token".to_string()),
        JwtError::InvalidToken | JwtError::InvalidSubject => {
            (StatusCode::UNAUTHORIZED, "invalid auth token".to_string())
        }
    }
}

async fn handle_socket(socket: WebSocket, state: WsApiState, user_id: Uuid) {
    let session_id = Uuid::new_v4();
    state.ws_hub.register_session(session_id).await;

    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();
    let forward_task = tokio::spawn(async move {
        while let Some(message) = rx.recv().await {
            if sender.send(message).await.is_err() {
                break;
            }
        }
    });

    send_event(
        &tx,
        WsServerEvent::Ack {
            action: "connected".to_string(),
        },
    );

    while let Some(Ok(message)) = receiver.next().await {
        if let Message::Text(text) = message {
            match serde_json::from_str::<WsClientCommand>(&text) {
                Ok(command) => {
                    handle_command(&state, &tx, session_id, user_id, command).await;
                }
                Err(error) => {
                    send_event(
                        &tx,
                        WsServerEvent::Error {
                            message: format!("invalid command payload: {error}"),
                        },
                    );
                }
            }
        }
    }

    state.ws_hub.unregister_session(session_id).await;
    forward_task.abort();
}

async fn handle_command(
    state: &WsApiState,
    tx: &mpsc::UnboundedSender<Message>,
    session_id: Uuid,
    user_id: Uuid,
    command: WsClientCommand,
) {
    match command {
        WsClientCommand::Subscribe { room_id } => {
            state.ws_hub.subscribe(session_id, room_id, tx.clone()).await;
            send_event(
                tx,
                WsServerEvent::Ack {
                    action: format!("subscribed:{room_id}"),
                },
            );
        }
        WsClientCommand::Unsubscribe { room_id } => {
            state.ws_hub.unsubscribe(session_id, room_id).await;
            send_event(
                tx,
                WsServerEvent::Ack {
                    action: format!("unsubscribed:{room_id}"),
                },
            );
        }
        WsClientCommand::JoinRoom { room_id } => {
            let result = state
                .join_use_case_builder
                .build()
                .execute(JoinRoomRequest { room_id, user_id })
                .await;
            match result {
                Ok(_) => send_event(
                    tx,
                    WsServerEvent::Ack {
                        action: format!("joined:{room_id}"),
                    },
                ),
                Err(error) => send_event(
                    tx,
                    WsServerEvent::Error {
                        message: error.to_string(),
                    },
                ),
            }
        }
        WsClientCommand::LeaveRoom { room_id } => {
            state.ws_hub.unsubscribe(session_id, room_id).await;
            let event = RoomEvent::user_left(room_id, user_id);
            let publish_result = state.event_publisher.publish(&event).await;
            if let Err(error) = publish_result {
                send_event(
                    tx,
                    WsServerEvent::Error {
                        message: error.to_string(),
                    },
                );
            } else {
                send_event(
                    tx,
                    WsServerEvent::Ack {
                        action: format!("left:{room_id}"),
                    },
                );
            }
        }
        WsClientCommand::SendMessage { room_id, message } => {
            let result = state
                .post_message_use_case_builder
                .build()
                .execute(PostRoomMessageRequest {
                    room_id,
                    user_id,
                    message,
                })
                .await;
            match result {
                Ok(event) => send_event(
                    tx,
                    WsServerEvent::RoomEvent {
                        payload: event.payload,
                    },
                ),
                Err(error) => send_event(
                    tx,
                    WsServerEvent::Error {
                        message: error.to_string(),
                    },
                ),
            }
        }
        WsClientCommand::Heartbeat { room_id } => {
            let event = RoomEvent::presence_heartbeat(room_id, user_id);
            let publish_result = state.event_publisher.publish(&event).await;
            if let Err(error) = publish_result {
                send_event(
                    tx,
                    WsServerEvent::Error {
                        message: error.to_string(),
                    },
                );
            } else {
                send_event(
                    tx,
                    WsServerEvent::PresenceUpdate { room_id, user_id },
                );
            }
        }
    }
}

fn send_event(tx: &mpsc::UnboundedSender<Message>, event: WsServerEvent) {
    match serde_json::to_string(&event) {
        Ok(payload) => {
            let _ = tx.send(Message::Text(payload.into()));
        }
        Err(error) => {
            let _ = tx.send(Message::Text(
                format!(r#"{{"type":"error","message":"{}"}}"#, error).into(),
            ));
        }
    }
}
