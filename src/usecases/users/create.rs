use std::sync::Arc;

use crate::domain::users::{User, UserValidationError};
use crate::repositories::users::{UserRepository, UserRepositoryError};

#[derive(Clone)]
pub struct CreateUserUseCase {
    user_repository: Arc<dyn UserRepository>,
}

impl CreateUserUseCase {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub async fn execute(&self, request: CreateUserRequest) -> Result<User, UserUseCaseError> {
        let user = User::new(request.username, request.last_ip)?;
        self.user_repository.create(user).await.map_err(Into::into)
    }
}

pub struct CreateUserRequest {
    pub username: String,
    pub last_ip: String,
}

#[derive(Debug, thiserror::Error)]
pub enum UserUseCaseError {
    #[error(transparent)]
    Validation(#[from] UserValidationError),
    #[error(transparent)]
    Repository(#[from] UserRepositoryError),
}
