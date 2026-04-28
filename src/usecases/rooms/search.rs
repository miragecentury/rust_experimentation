use std::sync::Arc;

use uuid::Uuid;

use crate::domain::rooms::{Pagination, RoomSearchFilter, RoomsPage};
use crate::repositories::rooms::RoomRepository;

use super::create::RoomUseCaseError;

#[derive(Clone)]
pub struct SearchRoomsUseCase {
    room_repository: Arc<dyn RoomRepository>,
}

impl SearchRoomsUseCase {
    pub fn new(room_repository: Arc<dyn RoomRepository>) -> Self {
        Self { room_repository }
    }

    pub async fn execute(
        &self,
        request: SearchRoomsRequest,
    ) -> Result<RoomsPage, RoomUseCaseError> {
        let filter = RoomSearchFilter {
            id: request.id,
            title: request.title,
            description: request.description,
            include_deleted: request.include_deleted,
        };
        let pagination = Pagination {
            page: request.page.unwrap_or(1).max(1),
            page_size: request.page_size.unwrap_or(50).clamp(1, 200),
        };

        self.room_repository
            .search(filter, pagination)
            .await
            .map_err(Into::into)
    }
}

pub struct SearchRoomsRequest {
    pub id: Option<Uuid>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub include_deleted: bool,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}
