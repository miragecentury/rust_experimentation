use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domain::users::{User, UsersPage};

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchUsersQueryParams {
    pub id: Option<Uuid>,
    pub username: Option<String>,
    pub include_deleted: Option<bool>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateUserPathParams {
    pub id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DeleteUserPathParams {
    pub id: Uuid,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateUserBody {
    pub username: String,
    pub last_ip: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateUserBody {
    pub username: String,
    pub last_ip: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub username: String,
    pub last_ip: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UsersResponse {
    pub users: Vec<UserResponse>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
}

impl From<User> for UserResponse {
    fn from(value: User) -> Self {
        Self {
            id: value.id,
            username: value.username,
            last_ip: value.last_ip,
            created_at: value.created_at,
            updated_at: value.updated_at,
            deleted_at: value.deleted_at,
        }
    }
}

impl From<UsersPage> for UsersResponse {
    fn from(value: UsersPage) -> Self {
        Self {
            users: value.users.into_iter().map(UserResponse::from).collect(),
            total: value.total,
            page: value.page,
            page_size: value.page_size,
        }
    }
}
