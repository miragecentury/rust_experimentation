use std::sync::Arc;

use uuid::Uuid;

use crate::domain::room_events::RoomEvent;
use crate::infrastructure::valkey::RoomEventPublisher;
use crate::repositories::room_events::RoomEventRepository;

use super::create::RoomUseCaseError;

#[derive(Clone)]
pub struct PostRoomMessageUseCase {
    room_event_repository: Arc<dyn RoomEventRepository>,
    event_publisher: Arc<dyn RoomEventPublisher>,
}

impl PostRoomMessageUseCase {
    pub fn new(
        room_event_repository: Arc<dyn RoomEventRepository>,
        event_publisher: Arc<dyn RoomEventPublisher>,
    ) -> Self {
        Self {
            room_event_repository,
            event_publisher,
        }
    }

    pub async fn execute(&self, request: PostRoomMessageRequest) -> Result<RoomEvent, RoomUseCaseError> {
        let event = RoomEvent::message_sent(request.room_id, request.user_id, request.message);
        self.room_event_repository.append(event.clone()).await?;
        self.event_publisher.publish(&event).await?;
        Ok(event)
    }
}

pub struct PostRoomMessageRequest {
    pub room_id: Uuid,
    pub user_id: Uuid,
    pub message: String,
}
