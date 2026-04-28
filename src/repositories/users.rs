use async_trait::async_trait;
use chrono::{DateTime, Utc};
use futures::TryStreamExt;
use mongodb::{
    bson::{doc, Bson},
    options::{FindOptions, IndexOptions},
    Collection, Database, IndexModel,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::rooms::Pagination;
use crate::domain::users::{User, UserSearchFilter, UsersPage};

#[derive(Debug, thiserror::Error)]
pub enum UserRepositoryError {
    #[error("user not found")]
    NotFound,
    #[error("username already exists")]
    DuplicateUsername,
    #[error("database error: {0}")]
    Database(#[from] mongodb::error::Error),
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create(&self, user: User) -> Result<User, UserRepositoryError>;
    async fn update(&self, id: Uuid, username: String, last_ip: String)
    -> Result<User, UserRepositoryError>;
    async fn search(
        &self,
        filter: UserSearchFilter,
        pagination: Pagination,
    ) -> Result<UsersPage, UserRepositoryError>;
    async fn delete(&self, id: Uuid) -> Result<(), UserRepositoryError>;
}

pub struct MongoUserRepository {
    collection: Collection<UserDocument>,
}

impl MongoUserRepository {
    pub fn new(db: Database) -> Self {
        let collection = db.collection::<UserDocument>("users");
        Self { collection }
    }

    async fn ensure_unique_username_index(&self) -> Result<(), UserRepositoryError> {
        let index = IndexModel::builder()
            .keys(doc! { "username": 1 })
            .options(IndexOptions::builder().unique(Some(true)).build())
            .build();
        self.collection
            .create_index(index)
            .await
            .map_err(map_database_error)?;
        Ok(())
    }
}

#[async_trait]
impl UserRepository for MongoUserRepository {
    async fn create(&self, user: User) -> Result<User, UserRepositoryError> {
        self.ensure_unique_username_index().await?;
        self.collection
            .insert_one(UserDocument::from(user.clone()))
            .await
            .map_err(map_database_error)?;
        Ok(user)
    }

    async fn update(
        &self,
        id: Uuid,
        username: String,
        last_ip: String,
    ) -> Result<User, UserRepositoryError> {
        self.ensure_unique_username_index().await?;
        let now = Utc::now();
        let updated = self
            .collection
            .find_one_and_update(
                doc! { "id": id.to_string(), "deleted_at": Bson::Null },
                doc! { "$set": { "username": username, "last_ip": last_ip, "updated_at": now.to_rfc3339() } },
            )
            .await
            .map_err(map_database_error)?;

        match updated {
            Some(_) => {
                let found = self
                    .collection
                    .find_one(doc! { "id": id.to_string(), "deleted_at": Bson::Null })
                    .await
                    .map_err(map_database_error)?;
                found.map(User::from).ok_or(UserRepositoryError::NotFound)
            }
            None => Err(UserRepositoryError::NotFound),
        }
    }

    async fn search(
        &self,
        filter: UserSearchFilter,
        pagination: Pagination,
    ) -> Result<UsersPage, UserRepositoryError> {
        let mut mongo_filter = doc! {};
        if let Some(id) = filter.id {
            mongo_filter.insert("id", id.to_string());
        }
        if let Some(username) = filter.username {
            mongo_filter.insert("username", doc! { "$regex": username, "$options": "i" });
        }
        if !filter.include_deleted {
            mongo_filter.insert("deleted_at", Bson::Null);
        }

        let total = self
            .collection
            .count_documents(mongo_filter.clone())
            .await
            .map_err(map_database_error)?;
        let options = FindOptions::builder()
            .skip(Some(pagination.skip()))
            .limit(Some(pagination.page_size as i64))
            .build();
        let users = self
            .collection
            .find(mongo_filter)
            .with_options(options)
            .await
            .map_err(map_database_error)?
            .try_collect::<Vec<UserDocument>>()
            .await
            .map_err(map_database_error)?
            .into_iter()
            .map(User::from)
            .collect::<Vec<_>>();

        Ok(UsersPage {
            users,
            total,
            page: pagination.page,
            page_size: pagination.page_size,
        })
    }

    async fn delete(&self, id: Uuid) -> Result<(), UserRepositoryError> {
        let now = Utc::now().to_rfc3339();
        let result = self
            .collection
            .update_one(
                doc! { "id": id.to_string(), "deleted_at": Bson::Null },
                doc! { "$set": { "deleted_at": now.clone(), "updated_at": now } },
            )
            .await
            .map_err(map_database_error)?;
        if result.matched_count == 0 {
            return Err(UserRepositoryError::NotFound);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct UserDocument {
    id: String,
    username: String,
    last_ip: String,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<User> for UserDocument {
    fn from(value: User) -> Self {
        Self {
            id: value.id.to_string(),
            username: value.username,
            last_ip: value.last_ip,
            created_at: value.created_at.to_rfc3339(),
            updated_at: value.updated_at.to_rfc3339(),
            deleted_at: value.deleted_at.map(|x| x.to_rfc3339()),
        }
    }
}

impl From<UserDocument> for User {
    fn from(value: UserDocument) -> Self {
        Self {
            id: Uuid::parse_str(&value.id).unwrap_or_else(|_| Uuid::nil()),
            username: value.username,
            last_ip: value.last_ip,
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

fn map_database_error(error: mongodb::error::Error) -> UserRepositoryError {
    if error.kind.as_ref().to_string().contains("E11000") {
        return UserRepositoryError::DuplicateUsername;
    }
    UserRepositoryError::Database(error)
}
