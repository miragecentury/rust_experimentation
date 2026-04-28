use async_trait::async_trait;
use chrono::{DateTime, Utc};
use mongodb::{bson::doc, Collection, Database};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::room_events::RoomEvent;

#[derive(Debug, thiserror::Error)]
pub enum RoomEventRepositoryError {
    #[error("database error: {0}")]
    Database(#[from] mongodb::error::Error),
}

#[async_trait]
pub trait RoomEventRepository: Send + Sync {
    async fn append(&self, event: RoomEvent) -> Result<(), RoomEventRepositoryError>;
}

pub struct MongoRoomEventRepository {
    collection: Collection<RoomEventDocument>,
}

impl MongoRoomEventRepository {
    pub fn new(db: Database) -> Self {
        Self {
            collection: db.collection::<RoomEventDocument>("room_events"),
        }
    }
}

#[async_trait]
impl RoomEventRepository for MongoRoomEventRepository {
    async fn append(&self, event: RoomEvent) -> Result<(), RoomEventRepositoryError> {
        self.collection
            .insert_one(RoomEventDocument::from(event))
            .await?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RoomEventDocument {
    event_id: String,
    room_id: String,
    event_type: String,
    payload: serde_json::Value,
    created_at: String,
}

impl From<RoomEvent> for RoomEventDocument {
    fn from(value: RoomEvent) -> Self {
        Self {
            event_id: value.event_id.to_string(),
            room_id: value.room_id.to_string(),
            event_type: value.event_type,
            payload: value.payload,
            created_at: value.created_at.to_rfc3339(),
        }
    }
}

impl From<RoomEventDocument> for RoomEvent {
    fn from(value: RoomEventDocument) -> Self {
        Self {
            event_id: Uuid::parse_str(&value.event_id).unwrap_or_else(|_| Uuid::nil()),
            room_id: Uuid::parse_str(&value.room_id).unwrap_or_else(|_| Uuid::nil()),
            event_type: value.event_type,
            payload: value.payload,
            created_at: parse_dt(value.created_at),
        }
    }
}

fn parse_dt(value: String) -> DateTime<Utc> {
    chrono::DateTime::parse_from_rfc3339(&value)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}
