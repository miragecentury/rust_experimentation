use std::net::IpAddr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub last_ip: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl User {
    pub fn new(username: String, last_ip: String) -> Result<Self, UserValidationError> {
        let username = username.trim().to_string();
        if username.is_empty() {
            return Err(UserValidationError::EmptyUsername);
        }

        let last_ip = parse_and_normalize_ip(last_ip)?;
        let now = Utc::now();

        Ok(Self {
            id: Uuid::new_v4(),
            username,
            last_ip,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        })
    }

    pub fn normalize_ip(last_ip: String) -> Result<String, UserValidationError> {
        parse_and_normalize_ip(last_ip)
    }
}

fn parse_and_normalize_ip(value: String) -> Result<String, UserValidationError> {
    value
        .trim()
        .parse::<IpAddr>()
        .map(|ip| ip.to_string())
        .map_err(|_| UserValidationError::InvalidLastIp)
}

#[derive(Debug, Clone, Default)]
pub struct UserSearchFilter {
    pub id: Option<Uuid>,
    pub username: Option<String>,
    pub include_deleted: bool,
}

#[derive(Debug, Clone)]
pub struct UsersPage {
    pub users: Vec<User>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum UserValidationError {
    #[error("username must not be empty")]
    EmptyUsername,
    #[error("last_ip must be a valid IPv4 or IPv6 address")]
    InvalidLastIp,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_user_sets_defaults_and_canonical_ip() {
        let user = User::new(" alice ".to_string(), " 2001:0db8::1 ".to_string())
            .expect("user should be valid");
        assert_eq!(user.username, "alice");
        assert_eq!(user.last_ip, "2001:db8::1");
        assert_eq!(user.created_at, user.updated_at);
        assert!(user.deleted_at.is_none());
    }

    #[test]
    fn rejects_invalid_data() {
        let username_err = User::new("   ".to_string(), "127.0.0.1".to_string())
            .expect_err("must fail");
        assert!(matches!(username_err, UserValidationError::EmptyUsername));

        let ip_err =
            User::new("alice".to_string(), "invalid".to_string()).expect_err("must fail");
        assert!(matches!(ip_err, UserValidationError::InvalidLastIp));
    }
}
