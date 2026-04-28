use std::sync::Arc;

use uuid::Uuid;

use crate::domain::users::{User, UserValidationError};
use crate::repositories::users::UserRepository;

use super::create::UserUseCaseError;

#[derive(Clone)]
pub struct UpdateUserUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl UpdateUserUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(&self, request: UpdateUserRequest) -> Result<User, UserUseCaseError> {
        let username = request.username.trim().to_string();
        if username.is_empty() {
            return Err(UserUseCaseError::Validation(UserValidationError::EmptyUsername));
        }
        let last_ip = User::normalize_ip(request.last_ip)?;

        self.user_repository
            .update(request.id, username, last_ip)
            .await
            .map_err(Into::into)
    }
}

pub struct UpdateUserRequest {
    pub id: Uuid,
    pub username: String,
    pub last_ip: String,
}
