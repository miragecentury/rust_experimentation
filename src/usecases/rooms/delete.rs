use std::sync::Arc;

use uuid::Uuid;

use crate::repositories::rooms::RoomRepository;

use super::create::RoomUseCaseError;

#[derive(Clone)]
pub struct DeleteRoomUseCase {
    room_repository: Arc<dyn RoomRepository>,
}

impl DeleteRoomUseCase {
    pub fn new(room_repository: Arc<dyn RoomRepository>) -> Self {
        Self { room_repository }
    }

    pub async fn execute(&self, request: DeleteRoomRequest) -> Result<(), RoomUseCaseError> {
        self.room_repository
            .delete(request.id)
            .await
            .map_err(Into::into)
    }
}

pub struct DeleteRoomRequest {
    pub id: Uuid,
}
