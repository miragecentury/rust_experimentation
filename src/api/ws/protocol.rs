use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsClientCommand {
    Subscribe { room_id: Uuid },
    Unsubscribe { room_id: Uuid },
    JoinRoom { room_id: Uuid },
    LeaveRoom { room_id: Uuid },
    SendMessage { room_id: Uuid, message: String },
    Heartbeat { room_id: Uuid },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WsServerEvent {
    Ack { action: String },
    Error { message: String },
    RoomEvent { payload: serde_json::Value },
    PresenceUpdate { room_id: Uuid, user_id: Uuid },
}
