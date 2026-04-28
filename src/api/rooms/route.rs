use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post, put},
    Json, Router,
};

use crate::api::rooms::dto::{
    CreateRoomBody, DeleteRoomPathParams, JoinRoomPathParams, RoomMembershipResponse,
    RoomResponse, RoomsResponse, SearchRoomsQueryParams, UpdateRoomBody, UpdateRoomPathParams,
};
use crate::domain::presence::PresenceError;
use crate::repositories::room_memberships::RoomMembershipRepositoryError;
use crate::repositories::rooms::RoomRepositoryError;
use crate::usecases::rooms::{
    create::{CreateRoomRequest, RoomUseCaseError},
    delete::DeleteRoomRequest,
    join::JoinRoomRequest,
    search::SearchRoomsRequest,
    update::UpdateRoomRequest,
    CreateRoomUseCaseBuilder, DeleteRoomUseCaseBuilder, JoinRoomUseCaseBuilder,
    SearchRoomsUseCaseBuilder, UpdateRoomUseCaseBuilder,
};

#[derive(Clone)]
pub struct RoomsApiState {
    pub create_use_case_builder: CreateRoomUseCaseBuilder,
    pub update_use_case_builder: UpdateRoomUseCaseBuilder,
    pub search_use_case_builder: SearchRoomsUseCaseBuilder,
    pub delete_use_case_builder: DeleteRoomUseCaseBuilder,
    pub join_use_case_builder: JoinRoomUseCaseBuilder,
}

pub fn routes(state: RoomsApiState) -> Router {
    Router::new()
        .route("/", get(search_rooms).post(create_room))
        .route("/{id}", put(update_room).delete(delete_room))
        .route("/{id}/users/{user_id}/join", post(join_room))
        .with_state(state)
}

async fn search_rooms(
    State(state): State<RoomsApiState>,
    query: Query<SearchRoomsQueryParams>,
) -> Result<Json<RoomsResponse>, (StatusCode, String)> {
    let result = state
        .search_use_case_builder
        .build()
        .execute(SearchRoomsRequest {
            id: query.id,
            title: query.title.clone(),
            description: query.description.clone(),
            include_deleted: query.include_deleted.unwrap_or(false),
            page: query.page,
            page_size: query.page_size,
        })
        .await
        .map_err(map_use_case_error)?;

    Ok(Json(result.into()))
}

async fn update_room(
    State(state): State<RoomsApiState>,
    path: Path<UpdateRoomPathParams>,
    Json(body): Json<UpdateRoomBody>,
) -> Result<Json<RoomResponse>, (StatusCode, String)> {
    let room = state
        .update_use_case_builder
        .build()
        .execute(UpdateRoomRequest {
            id: path.id,
            title: body.title,
            description: body.description,
        })
        .await
        .map_err(map_use_case_error)?;

    Ok(Json(room.into()))
}

async fn create_room(
    State(state): State<RoomsApiState>,
    Json(body): Json<CreateRoomBody>,
) -> Result<(StatusCode, Json<RoomResponse>), (StatusCode, String)> {
    let room = state
        .create_use_case_builder
        .build()
        .execute(CreateRoomRequest {
            title: body.title,
            description: body.description,
        })
        .await
        .map_err(map_use_case_error)?;

    Ok((StatusCode::CREATED, Json(room.into())))
}

async fn delete_room(
    State(state): State<RoomsApiState>,
    path: Path<DeleteRoomPathParams>,
) -> Result<StatusCode, (StatusCode, String)> {
    state
        .delete_use_case_builder
        .build()
        .execute(DeleteRoomRequest { id: path.id })
        .await
        .map_err(map_use_case_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn join_room(
    State(state): State<RoomsApiState>,
    path: Path<JoinRoomPathParams>,
) -> Result<(StatusCode, Json<RoomMembershipResponse>), (StatusCode, String)> {
    let membership = state
        .join_use_case_builder
        .build()
        .execute(JoinRoomRequest {
            room_id: path.id,
            user_id: path.user_id,
        })
        .await
        .map_err(map_use_case_error)?;

    Ok((StatusCode::CREATED, Json(membership.into())))
}

fn map_use_case_error(error: RoomUseCaseError) -> (StatusCode, String) {
    match error {
        RoomUseCaseError::Validation(message) => (StatusCode::BAD_REQUEST, message.to_string()),
        RoomUseCaseError::Repository(RoomRepositoryError::NotFound) => {
            (StatusCode::NOT_FOUND, "room not found".to_string())
        }
        RoomUseCaseError::Repository(RoomRepositoryError::Database(error)) => {
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        }
        RoomUseCaseError::Membership(RoomMembershipRepositoryError::RoomNotFound) => {
            (StatusCode::NOT_FOUND, "room not found".to_string())
        }
        RoomUseCaseError::Membership(RoomMembershipRepositoryError::UserNotFound) => {
            (StatusCode::NOT_FOUND, "user not found".to_string())
        }
        RoomUseCaseError::Membership(RoomMembershipRepositoryError::DuplicateMembership) => {
            (StatusCode::CONFLICT, "user already joined room".to_string())
        }
        RoomUseCaseError::Membership(RoomMembershipRepositoryError::Database(error)) => {
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        }
        RoomUseCaseError::EventStore(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()),
        RoomUseCaseError::EventPublisher(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()),
        RoomUseCaseError::Presence(PresenceError::ProviderUnavailable) => {
            (StatusCode::INTERNAL_SERVER_ERROR, "presence provider unavailable".to_string())
        }
    }
}
