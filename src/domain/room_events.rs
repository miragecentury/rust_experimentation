use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomEvent {
    pub event_id: Uuid,
    pub room_id: Uuid,
    pub event_type: String,
    pub payload: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

impl RoomEvent {
    pub fn user_joined(room_id: Uuid, user_id: Uuid) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            room_id,
            event_type: "user_joined".to_string(),
            payload: serde_json::json!({ "room_id": room_id, "user_id": user_id }),
            created_at: Utc::now(),
        }
    }

    pub fn user_left(room_id: Uuid, user_id: Uuid) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            room_id,
            event_type: "user_left".to_string(),
            payload: serde_json::json!({ "room_id": room_id, "user_id": user_id }),
            created_at: Utc::now(),
        }
    }

    pub fn message_sent(room_id: Uuid, user_id: Uuid, message: String) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            room_id,
            event_type: "message_sent".to_string(),
            payload: serde_json::json!({
                "room_id": room_id,
                "user_id": user_id,
                "message": message
            }),
            created_at: Utc::now(),
        }
    }

    pub fn presence_heartbeat(room_id: Uuid, user_id: Uuid) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            room_id,
            event_type: "presence_update".to_string(),
            payload: serde_json::json!({ "room_id": room_id, "user_id": user_id }),
            created_at: Utc::now(),
        }
    }
}
