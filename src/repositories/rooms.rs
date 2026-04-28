use async_trait::async_trait;
use chrono::{DateTime, Utc};
use futures::TryStreamExt;
use mongodb::{
    bson::{doc, Bson},
    options::FindOptions,
    Collection, Database,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::rooms::{Pagination, Room, RoomSearchFilter, RoomsPage};

#[derive(Debug, thiserror::Error)]
pub enum RoomRepositoryError {
    #[error("room not found")]
    NotFound,
    #[error("database error: {0}")]
    Database(#[from] mongodb::error::Error),
}

#[async_trait]
pub trait RoomRepository: Send + Sync {
    async fn create(&self, room: Room) -> Result<Room, RoomRepositoryError>;
    async fn update(
        &self,
        id: Uuid,
        title: String,
        description: String,
    ) -> Result<Room, RoomRepositoryError>;
    async fn search(
        &self,
        filter: RoomSearchFilter,
        pagination: Pagination,
    ) -> Result<RoomsPage, RoomRepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<(), RoomRepositoryError>;
}

pub struct MongoRoomRepository {
    collection: Collection<RoomDocument>,
}

impl MongoRoomRepository {
    pub fn new(db: Database) -> Self {
        Self {
            collection: db.collection::<RoomDocument>("rooms"),
        }
    }
}

#[async_trait]
impl RoomRepository for MongoRoomRepository {
    async fn create(&self, room: Room) -> Result<Room, RoomRepositoryError> {
        self.collection
            .insert_one(RoomDocument::from(room.clone()))
            .await?;
        Ok(room)
    }

    async fn update(
        &self,
        id: Uuid,
        title: String,
        description: String,
    ) -> Result<Room, RoomRepositoryError> {
        let now = Utc::now();
        let updated = self
            .collection
            .find_one_and_update(
                doc! { "id": id.to_string(), "deleted_at": Bson::Null },
                doc! { "$set": { "title": title, "description": description, "updated_at": now.to_rfc3339() } },
            )
            .await?;

        match updated {
            Some(_) => {
                let found = self
                    .collection
                    .find_one(doc! { "id": id.to_string(), "deleted_at": Bson::Null })
                    .await?;
                found.map(Room::from).ok_or(RoomRepositoryError::NotFound)
            }
            None => Err(RoomRepositoryError::NotFound),
        }
    }

    async fn search(
        &self,
        filter: RoomSearchFilter,
        pagination: Pagination,
    ) -> Result<RoomsPage, RoomRepositoryError> {
        let mut mongo_filter = doc! {};
        if let Some(id) = filter.id {
            mongo_filter.insert("id", id.to_string());
        }
        if let Some(title) = filter.title {
            mongo_filter.insert("title", doc! { "$regex": title, "$options": "i" });
        }
        if let Some(description) = filter.description {
            mongo_filter.insert(
                "description",
                doc! { "$regex": description, "$options": "i" },
            );
        }
        if !filter.include_deleted {
            mongo_filter.insert("deleted_at", Bson::Null);
        }

        let total = self
            .collection
            .count_documents(mongo_filter.clone())
            .await?;
        let options = FindOptions::builder()
            .skip(Some(pagination.skip()))
            .limit(Some(pagination.page_size as i64))
            .build();
        let rooms = self
            .collection
            .find(mongo_filter)
            .with_options(options)
            .await?
            .try_collect::<Vec<RoomDocument>>()
            .await?
            .into_iter()
            .map(Room::from)
            .collect::<Vec<_>>();

        Ok(RoomsPage {
            rooms,
            total,
            page: pagination.page,
            page_size: pagination.page_size,
        })
    }

    async fn delete(&self, id: Uuid) -> Result<(), RoomRepositoryError> {
        let now = Utc::now().to_rfc3339();
        let result = self
            .collection
            .update_one(
                doc! { "id": id.to_string(), "deleted_at": Bson::Null },
                doc! { "$set": { "deleted_at": now.clone(), "updated_at": now } },
            )
            .await?;
        if result.matched_count == 0 {
            return Err(RoomRepositoryError::NotFound);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct RoomDocument {
    id: String,
    title: String,
    description: String,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<Room> for RoomDocument {
    fn from(value: Room) -> Self {
        Self {
            id: value.id.to_string(),
            title: value.title,
            description: value.description,
            created_at: value.created_at.to_rfc3339(),
            updated_at: value.updated_at.to_rfc3339(),
            deleted_at: value.deleted_at.map(|x| x.to_rfc3339()),
        }
    }
}

impl From<RoomDocument> for Room {
    fn from(value: RoomDocument) -> Self {
        Self {
            id: Uuid::parse_str(&value.id).unwrap_or_else(|_| Uuid::nil()),
            title: value.title,
            description: value.description,
            created_at: parse_dt(value.created_at),
            updated_at: parse_dt(value.updated_at),
            deleted_at: value.deleted_at.map(parse_dt),
        }
    }
}

fn parse_dt(value: String) -> DateTime<Utc> {
    chrono::DateTime::parse_from_rfc3339(&value)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}
