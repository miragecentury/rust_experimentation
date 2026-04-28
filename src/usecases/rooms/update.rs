use std::sync::Arc;

use uuid::Uuid;

use crate::domain::rooms::Room;
use crate::repositories::rooms::RoomRepository;

use super::create::RoomUseCaseError;

#[derive(Clone)]
pub struct UpdateRoomUseCase {
    room_repository: Arc<dyn RoomRepository>,
}

impl UpdateRoomUseCase {
    pub fn new(room_repository: Arc<dyn RoomRepository>) -> Self {
        Self { room_repository }
    }

    pub async fn execute(&self, request: UpdateRoomRequest) -> Result<Room, RoomUseCaseError> {
        if request.title.trim().is_empty() {
            return Err(RoomUseCaseError::Validation(
                crate::domain::rooms::RoomValidationError::EmptyTitle,
            ));
        }
        if request.description.trim().is_empty() {
            return Err(RoomUseCaseError::Validation(
                crate::domain::rooms::RoomValidationError::EmptyDescription,
            ));
        }

        self.room_repository
            .update(request.id, request.title, request.description)
            .await
            .map_err(Into::into)
    }
}

pub struct UpdateRoomRequest {
    pub id: Uuid,
    pub title: String,
    pub description: String,
}
