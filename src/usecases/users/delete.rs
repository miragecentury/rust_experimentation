use std::sync::Arc;

use uuid::Uuid;

use crate::repositories::users::UserRepository;

use super::create::UserUseCaseError;

#[derive(Clone)]
pub struct DeleteUserUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl DeleteUserUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(&self, request: DeleteUserRequest) -> Result<(), UserUseCaseError> {
        self.user_repository
            .delete(request.id)
            .await
            .map_err(Into::into)
    }
}

pub struct DeleteUserRequest {
    pub id: Uuid,
}
