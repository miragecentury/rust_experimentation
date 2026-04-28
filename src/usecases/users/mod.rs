use std::sync::Arc;

use crate::repositories::users::UserRepository;

pub mod create;
pub mod delete;
pub mod search;
pub mod update;

#[derive(Clone)]
pub struct CreateUserUseCaseBuilder {
    user_repository: Arc<dyn UserRepository>,
}

impl CreateUserUseCaseBuilder {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub fn build(&self) -> create::CreateUserUseCase {
        create::CreateUserUseCase::new(self.user_repository.clone())
    }
}

#[derive(Clone)]
pub struct UpdateUserUseCaseBuilder {
    user_repository: Arc<dyn UserRepository>,
}

impl UpdateUserUseCaseBuilder {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub fn build(&self) -> update::UpdateUserUseCase {
        update::UpdateUserUseCase::new(self.user_repository.clone())
    }
}

#[derive(Clone)]
pub struct SearchUsersUseCaseBuilder {
    user_repository: Arc<dyn UserRepository>,
}

impl SearchUsersUseCaseBuilder {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub fn build(&self) -> search::SearchUsersUseCase {
        search::SearchUsersUseCase::new(self.user_repository.clone())
    }
}

#[derive(Clone)]
pub struct DeleteUserUseCaseBuilder {
    user_repository: Arc<dyn UserRepository>,
}

impl DeleteUserUseCaseBuilder {
    pub fn new(user_repository: Arc<dyn UserRepository>) -> Self {
        Self { user_repository }
    }

    pub fn build(&self) -> delete::DeleteUserUseCase {
        delete::DeleteUserUseCase::new(self.user_repository.clone())
    }
}
