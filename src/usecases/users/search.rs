use std::sync::Arc;

use uuid::Uuid;

use crate::domain::rooms::Pagination;
use crate::domain::users::{UserSearchFilter, UsersPage};
use crate::repositories::users::UserRepository;

use super::create::UserUseCaseError;

#[derive(Clone)]
pub struct SearchUsersUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl SearchUsersUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(
        &self,
        request: SearchUsersRequest,
    ) -> Result<UsersPage, UserUseCaseError> {
        let filter = UserSearchFilter {
            id: request.id,
            username: request.username,
            include_deleted: request.include_deleted,
        };
        let pagination = Pagination {
            page: request.page.unwrap_or(1).max(1),
            page_size: request.page_size.unwrap_or(50).clamp(1, 200),
        };

        self.user_repository
            .search(filter, pagination)
            .await
            .map_err(Into::into)
    }
}

pub struct SearchUsersRequest {
    pub id: Option<Uuid>,
    pub username: Option<String>,
    pub include_deleted: bool,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}
