use std::sync::Arc;

use crate::domain::presence::UserPresencePort;
use crate::infrastructure::valkey::RoomEventPublisher;
use crate::repositories::room_events::RoomEventRepository;
use crate::repositories::room_memberships::RoomMembershipRepository;
use crate::repositories::rooms::RoomRepository;

pub mod create;
pub mod delete;
pub mod join;
pub mod post_message;
pub mod search;
pub mod update;

#[derive(Clone)]
pub struct CreateRoomUseCaseBuilder {
    room_repository: Arc<dyn RoomRepository>,
}

impl CreateRoomUseCaseBuilder {
    pub fn new(room_repository: Arc<dyn RoomRepository>) -> Self {
        Self { room_repository }
    }

    pub fn build(&self) -> create::CreateRoomUseCase {
        create::CreateRoomUseCase::new(self.room_repository.clone())
    }
}

#[derive(Clone)]
pub struct UpdateRoomUseCaseBuilder {
    room_repository: Arc<dyn RoomRepository>,
}

impl UpdateRoomUseCaseBuilder {
    pub fn new(room_repository: Arc<dyn RoomRepository>) -> Self {
        Self { room_repository }
    }

    pub fn build(&self) -> update::UpdateRoomUseCase {
        update::UpdateRoomUseCase::new(self.room_repository.clone())
    }
}

#[derive(Clone)]
pub struct SearchRoomsUseCaseBuilder {
    room_repository: Arc<dyn RoomRepository>,
}

impl SearchRoomsUseCaseBuilder {
    pub fn new(room_repository: Arc<dyn RoomRepository>) -> Self {
        Self { room_repository }
    }

    pub fn build(&self) -> search::SearchRoomsUseCase {
        search::SearchRoomsUseCase::new(self.room_repository.clone())
    }
}

#[derive(Clone)]
pub struct DeleteRoomUseCaseBuilder {
    room_repository: Arc<dyn RoomRepository>,
}

impl DeleteRoomUseCaseBuilder {
    pub fn new(room_repository: Arc<dyn RoomRepository>) -> Self {
        Self { room_repository }
    }

    pub fn build(&self) -> delete::DeleteRoomUseCase {
        delete::DeleteRoomUseCase::new(self.room_repository.clone())
    }
}

#[derive(Clone)]
pub struct JoinRoomUseCaseBuilder {
    membership_repository: Arc<dyn RoomMembershipRepository>,
    event_publisher: Arc<dyn RoomEventPublisher>,
    presence_port: Arc<dyn UserPresencePort>,
}

impl JoinRoomUseCaseBuilder {
    pub fn new(
        membership_repository: Arc<dyn RoomMembershipRepository>,
        event_publisher: Arc<dyn RoomEventPublisher>,
        presence_port: Arc<dyn UserPresencePort>,
    ) -> Self {
        Self {
            membership_repository,
            event_publisher,
            presence_port,
        }
    }

    pub fn build(&self) -> join::JoinRoomUseCase {
        join::JoinRoomUseCase::new(
            self.membership_repository.clone(),
            self.event_publisher.clone(),
            self.presence_port.clone(),
        )
    }
}

#[derive(Clone)]
pub struct PostRoomMessageUseCaseBuilder {
    room_event_repository: Arc<dyn RoomEventRepository>,
    event_publisher: Arc<dyn RoomEventPublisher>,
}

impl PostRoomMessageUseCaseBuilder {
    pub fn new(
        room_event_repository: Arc<dyn RoomEventRepository>,
        event_publisher: Arc<dyn RoomEventPublisher>,
    ) -> Self {
        Self {
            room_event_repository,
            event_publisher,
        }
    }

    pub fn build(&self) -> post_message::PostRoomMessageUseCase {
        post_message::PostRoomMessageUseCase::new(
            self.room_event_repository.clone(),
            self.event_publisher.clone(),
        )
    }
}
