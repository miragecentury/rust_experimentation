use async_trait::async_trait;
use chrono::{DateTime, Utc};
use mongodb::{
    bson::doc,
    options::IndexOptions,
    Collection, Database, IndexModel,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::room_membership::RoomMembership;

#[derive(Debug, thiserror::Error)]
pub enum RoomMembershipRepositoryError {
    #[error("room not found")]
    RoomNotFound,
    #[error("user not found")]
    UserNotFound,
    #[error("membership already exists")]
    DuplicateMembership,
    #[error("database error: {0}")]
    Database(#[from] mongodb::error::Error),
}

#[async_trait]
pub trait RoomMembershipRepository: Send + Sync {
    async fn join_room(
        &self,
        room_id: Uuid,
        user_id: Uuid,
    ) -> Result<RoomMembership, RoomMembershipRepositoryError>;
}

pub struct MongoRoomMembershipRepository {
    memberships: Collection<RoomMembershipDocument>,
    rooms: Collection<ExistenceDocument>,
    users: Collection<ExistenceDocument>,
}

impl MongoRoomMembershipRepository {
    pub fn new(db: Database) -> Self {
        Self {
            memberships: db.collection::<RoomMembershipDocument>("room_memberships"),
            rooms: db.collection::<ExistenceDocument>("rooms"),
            users: db.collection::<ExistenceDocument>("users"),
        }
    }

    async fn ensure_unique_membership_index(&self) -> Result<(), RoomMembershipRepositoryError> {
        let index = IndexModel::builder()
            .keys(doc! { "room_id": 1, "user_id": 1 })
            .options(IndexOptions::builder().unique(Some(true)).build())
            .build();
        self.memberships.create_index(index).await?;
        Ok(())
    }
}

#[async_trait]
impl RoomMembershipRepository for MongoRoomMembershipRepository {
    async fn join_room(
        &self,
        room_id: Uuid,
        user_id: Uuid,
    ) -> Result<RoomMembership, RoomMembershipRepositoryError> {
        self.ensure_unique_membership_index().await?;

        let room_exists = self
            .rooms
            .find_one(doc! { "id": room_id.to_string(), "deleted_at": mongodb::bson::Bson::Null })
            .await?;
        if room_exists.is_none() {
            return Err(RoomMembershipRepositoryError::RoomNotFound);
        }

        let user_exists = self
            .users
            .find_one(doc! { "id": user_id.to_string(), "deleted_at": mongodb::bson::Bson::Null })
            .await?;
        if user_exists.is_none() {
            return Err(RoomMembershipRepositoryError::UserNotFound);
        }

        let membership = RoomMembership::new(room_id, user_id);
        self.memberships
            .insert_one(RoomMembershipDocument::from(membership.clone()))
            .await
            .map_err(map_database_error)?;
        Ok(membership)
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct ExistenceDocument {
    id: String,
    deleted_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RoomMembershipDocument {
    id: String,
    room_id: String,
    user_id: String,
    created_at: String,
}

impl From<RoomMembership> for RoomMembershipDocument {
    fn from(value: RoomMembership) -> Self {
        Self {
            id: value.id.to_string(),
            room_id: value.room_id.to_string(),
            user_id: value.user_id.to_string(),
            created_at: value.created_at.to_rfc3339(),
        }
    }
}

impl From<RoomMembershipDocument> for RoomMembership {
    fn from(value: RoomMembershipDocument) -> Self {
        Self {
            id: Uuid::parse_str(&value.id).unwrap_or_else(|_| Uuid::nil()),
            room_id: Uuid::parse_str(&value.room_id).unwrap_or_else(|_| Uuid::nil()),
            user_id: Uuid::parse_str(&value.user_id).unwrap_or_else(|_| Uuid::nil()),
            created_at: parse_dt(value.created_at),
        }
    }
}

fn parse_dt(value: String) -> DateTime<Utc> {
    chrono::DateTime::parse_from_rfc3339(&value)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

fn map_database_error(error: mongodb::error::Error) -> RoomMembershipRepositoryError {
    if error.kind.as_ref().to_string().contains("E11000") {
        return RoomMembershipRepositoryError::DuplicateMembership;
    }
    RoomMembershipRepositoryError::Database(error)
}
