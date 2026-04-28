use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomMembership {
    pub id: Uuid,
    pub room_id: Uuid,
    pub user_id: Uuid,
    pub created_at: DateTime<Utc>,
}

impl RoomMembership {
    pub fn new(room_id: Uuid, user_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            room_id,
            user_id,
            created_at: Utc::now(),
        }
    }
}
