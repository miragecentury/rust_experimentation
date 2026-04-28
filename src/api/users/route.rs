use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::header::SET_COOKIE,
    http::{HeaderValue, StatusCode},
    response::{AppendHeaders, IntoResponse},
    routing::{get, put},
    Json, Router,
};

use crate::api::users::dto::{
    CreateUserBody, DeleteUserPathParams, SearchUsersQueryParams, UpdateUserBody,
    UpdateUserPathParams, UserResponse, UsersResponse,
};
use crate::repositories::users::UserRepositoryError;
use crate::security::jwt::{build_auth_set_cookie, JwtIssueError, JwtIssuer};
use crate::usecases::users::{
    create::{CreateUserRequest, UserUseCaseError},
    delete::DeleteUserRequest,
    search::SearchUsersRequest,
    update::UpdateUserRequest,
    CreateUserUseCaseBuilder, DeleteUserUseCaseBuilder, SearchUsersUseCaseBuilder,
    UpdateUserUseCaseBuilder,
};

#[derive(Clone)]
pub struct UsersApiState {
    pub jwt_issuer: Arc<JwtIssuer>,
    pub jwt_cookie_secure: bool,
    pub create_use_case_builder: CreateUserUseCaseBuilder,
    pub update_use_case_builder: UpdateUserUseCaseBuilder,
    pub search_use_case_builder: SearchUsersUseCaseBuilder,
    pub delete_use_case_builder: DeleteUserUseCaseBuilder,
}

pub fn routes(state: UsersApiState) -> Router {
    Router::new()
        .route("/", get(search_users).post(create_user))
        .route("/{id}", put(update_user).delete(delete_user))
        .with_state(state)
}

async fn search_users(
    State(state): State<UsersApiState>,
    query: Query<SearchUsersQueryParams>,
) -> Result<Json<UsersResponse>, (StatusCode, String)> {
    let result = state
        .search_use_case_builder
        .build()
        .execute(SearchUsersRequest {
            id: query.id,
            username: query.username.clone(),
            include_deleted: query.include_deleted.unwrap_or(false),
            page: query.page,
            page_size: query.page_size,
        })
        .await
        .map_err(map_use_case_error)?;

    Ok(Json(result.into()))
}

async fn create_user(
    State(state): State<UsersApiState>,
    Json(body): Json<CreateUserBody>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let user = state
        .create_use_case_builder
        .build()
        .execute(CreateUserRequest {
            username: body.username,
            last_ip: body.last_ip,
        })
        .await
        .map_err(map_use_case_error)?;

    let jwt = state
        .jwt_issuer
        .issue_for_user(user.id)
        .map_err(map_jwt_issue_error)?;
    let set_cookie = build_auth_set_cookie(
        &jwt,
        state.jwt_issuer.ttl_secs(),
        state.jwt_cookie_secure,
    );
    let cookie_header = HeaderValue::from_str(&set_cookie).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "invalid Set-Cookie header".to_string(),
        )
    })?;

    Ok((
        StatusCode::CREATED,
        AppendHeaders([(SET_COOKIE, cookie_header)]),
        Json(UserResponse::from(user)),
    ))
}

async fn update_user(
    State(state): State<UsersApiState>,
    path: Path<UpdateUserPathParams>,
    Json(body): Json<UpdateUserBody>,
) -> Result<Json<UserResponse>, (StatusCode, String)> {
    let user = state
        .update_use_case_builder
        .build()
        .execute(UpdateUserRequest {
            id: path.id,
            username: body.username,
            last_ip: body.last_ip,
        })
        .await
        .map_err(map_use_case_error)?;

    Ok(Json(user.into()))
}

async fn delete_user(
    State(state): State<UsersApiState>,
    path: Path<DeleteUserPathParams>,
) -> Result<StatusCode, (StatusCode, String)> {
    state
        .delete_use_case_builder
        .build()
        .execute(DeleteUserRequest { id: path.id })
        .await
        .map_err(map_use_case_error)?;
    Ok(StatusCode::NO_CONTENT)
}

fn map_jwt_issue_error(error: JwtIssueError) -> (StatusCode, String) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        error.to_string(),
    )
}

fn map_use_case_error(error: UserUseCaseError) -> (StatusCode, String) {
    match error {
        UserUseCaseError::Validation(message) => (StatusCode::BAD_REQUEST, message.to_string()),
        UserUseCaseError::Repository(UserRepositoryError::NotFound) => {
            (StatusCode::NOT_FOUND, "user not found".to_string())
        }
        UserUseCaseError::Repository(UserRepositoryError::DuplicateUsername) => {
            (StatusCode::BAD_REQUEST, "username already exists".to_string())
        }
        UserUseCaseError::Repository(UserRepositoryError::Database(error)) => {
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        }
    }
}
