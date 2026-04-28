use std::sync::Arc;

use crate::domain::presence::PresenceError;
use crate::domain::rooms::{Room, RoomValidationError};
use crate::infrastructure::valkey::RoomEventPublisherError;
use crate::repositories::room_events::RoomEventRepositoryError;
use crate::repositories::room_memberships::RoomMembershipRepositoryError;
use crate::repositories::rooms::{RoomRepository, RoomRepositoryError};

#[derive(Clone)]
pub struct CreateRoomUseCase {
    room_repository: Arc<dyn RoomRepository>,
}

impl CreateRoomUseCase {
    pub fn new(room_repository: Arc<dyn RoomRepository>) -> Self {
        Self { room_repository }
    }

    pub async fn execute(&self, request: CreateRoomRequest) -> Result<Room, RoomUseCaseError> {
        let room = Room::new(request.title, request.description)?;
        self.room_repository.create(room).await.map_err(Into::into)
    }
}

pub struct CreateRoomRequest {
    pub title: String,
    pub description: String,
}

#[derive(Debug, thiserror::Error)]
pub enum RoomUseCaseError {
    #[error(transparent)]
    Validation(#[from] RoomValidationError),
    #[error(transparent)]
    Repository(#[from] RoomRepositoryError),
    #[error(transparent)]
    Membership(#[from] RoomMembershipRepositoryError),
    #[error(transparent)]
    EventPublisher(#[from] RoomEventPublisherError),
    #[error(transparent)]
    EventStore(#[from] RoomEventRepositoryError),
    #[error(transparent)]
    Presence(#[from] PresenceError),
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use async_trait::async_trait;
    use uuid::Uuid;

    use crate::domain::rooms::{Pagination, RoomSearchFilter, RoomsPage};

    use super::*;

    struct MockRoomRepository;

    #[async_trait]
    impl RoomRepository for MockRoomRepository {
        async fn create(&self, room: Room) -> Result<Room, RoomRepositoryError> {
            Ok(room)
        }

        async fn update(
            &self,
            _id: Uuid,
            _title: String,
            _description: String,
        ) -> Result<Room, RoomRepositoryError> {
            Err(RoomRepositoryError::NotFound)
        }

        async fn search(
            &self,
            _filter: RoomSearchFilter,
            _pagination: Pagination,
        ) -> Result<RoomsPage, RoomRepositoryError> {
            Ok(RoomsPage {
                rooms: vec![],
                total: 0,
                page: 1,
                page_size: 50,
            })
        }

        async fn delete(&self, _id: Uuid) -> Result<(), RoomRepositoryError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn create_use_case_creates_room() {
        let use_case = CreateRoomUseCase::new(Arc::new(MockRoomRepository));
        let room = use_case
            .execute(CreateRoomRequest {
                title: "Backend".to_string(),
                description: "Room for backend squad".to_string(),
            })
            .await
            .expect("create should work");

        assert_eq!(room.title, "Backend");
        assert_eq!(room.description, "Room for backend squad");
        assert!(room.deleted_at.is_none());
    }

    #[tokio::test]
    async fn create_use_case_returns_validation_error() {
        let use_case = CreateRoomUseCase::new(Arc::new(MockRoomRepository));
        let error = use_case
            .execute(CreateRoomRequest {
                title: "   ".to_string(),
                description: "Room for backend squad".to_string(),
            })
            .await
            .expect_err("validation should fail");

        assert!(matches!(
            error,
            RoomUseCaseError::Validation(RoomValidationError::EmptyTitle)
        ));
    }
}
