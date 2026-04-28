use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl Room {
    pub fn new(title: String, description: String) -> Result<Self, RoomValidationError> {
        let title = title.trim().to_string();
        let description = description.trim().to_string();

        if title.is_empty() {
            return Err(RoomValidationError::EmptyTitle);
        }
        if description.is_empty() {
            return Err(RoomValidationError::EmptyDescription);
        }

        let now = Utc::now();
        Ok(Self {
            id: Uuid::new_v4(),
            title,
            description,
            created_at: now,
            updated_at: now,
            deleted_at: None,
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct RoomSearchFilter {
    pub id: Option<Uuid>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub include_deleted: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Pagination {
    pub page: u64,
    pub page_size: u64,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 50,
        }
    }
}

impl Pagination {
    pub fn skip(self) -> u64 {
        self.page.saturating_sub(1).saturating_mul(self.page_size)
    }
}

#[derive(Debug, Clone)]
pub struct RoomsPage {
    pub rooms: Vec<Room>,
    pub total: u64,
    pub page: u64,
    pub page_size: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum RoomValidationError {
    #[error("title must not be empty")]
    EmptyTitle,
    #[error("description must not be empty")]
    EmptyDescription,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_room_sets_defaults_and_timestamps() {
        let room = Room::new(
            " Team room ".to_string(),
            " Main collaboration space ".to_string(),
        )
        .expect("room should be valid");

        assert_eq!(room.title, "Team room");
        assert_eq!(room.description, "Main collaboration space");
        assert!(room.deleted_at.is_none());
        assert_eq!(room.created_at, room.updated_at);
        assert_ne!(room.id, Uuid::nil());
    }

    #[test]
    fn new_room_rejects_empty_fields() {
        let title_err = Room::new("".to_string(), "desc".to_string()).expect_err("must fail");
        assert!(matches!(title_err, RoomValidationError::EmptyTitle));

        let description_err =
            Room::new("title".to_string(), "   ".to_string()).expect_err("must fail");
        assert!(matches!(
            description_err,
            RoomValidationError::EmptyDescription
        ));
    }

    #[test]
    fn pagination_skip_is_safe() {
        let pagination = Pagination {
            page: 3,
            page_size: 20,
        };
        assert_eq!(pagination.skip(), 40);

        let default_skip = Pagination::default().skip();
        assert_eq!(default_skip, 0);
    }
}
