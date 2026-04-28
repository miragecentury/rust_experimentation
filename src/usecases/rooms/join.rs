use std::sync::Arc;

use uuid::Uuid;

use crate::domain::presence::UserPresencePort;
use crate::domain::room_events::RoomEvent;
use crate::domain::room_membership::RoomMembership;
use crate::infrastructure::valkey::RoomEventPublisher;
use crate::repositories::room_memberships::RoomMembershipRepository;

use super::create::RoomUseCaseError;

#[derive(Clone)]
pub struct JoinRoomUseCase {
    membership_repository: Arc<dyn RoomMembershipRepository>,
    event_publisher: Arc<dyn RoomEventPublisher>,
    presence_port: Arc<dyn UserPresencePort>,
}

impl JoinRoomUseCase {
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

    pub async fn execute(
        &self,
        request: JoinRoomRequest,
    ) -> Result<RoomMembership, RoomUseCaseError> {
        let membership = self
            .membership_repository
            .join_room(request.room_id, request.user_id)
            .await?;

        self.presence_port.touch_active(request.user_id).await.ok();

        let event = RoomEvent::user_joined(request.room_id, request.user_id);
        self.event_publisher.publish(&event).await?;

        Ok(membership)
    }
}

pub struct JoinRoomRequest {
    pub room_id: Uuid,
    pub user_id: Uuid,
}

#[cfg(test)]
mod tests {
    use async_trait::async_trait;

    use crate::domain::presence::{PresenceError, UserPresencePort};
    use crate::infrastructure::valkey::{RoomEventPublisher, RoomEventPublisherError};
    use crate::repositories::room_memberships::{RoomMembershipRepository, RoomMembershipRepositoryError};

    use super::*;

    struct MockMembershipRepository;

    #[async_trait]
    impl RoomMembershipRepository for MockMembershipRepository {
        async fn join_room(
            &self,
            room_id: Uuid,
            user_id: Uuid,
        ) -> Result<RoomMembership, RoomMembershipRepositoryError> {
            Ok(RoomMembership::new(room_id, user_id))
        }
    }

    struct MockEventPublisher;

    #[async_trait]
    impl RoomEventPublisher for MockEventPublisher {
        async fn publish(&self, _event: &RoomEvent) -> Result<(), RoomEventPublisherError> {
            Ok(())
        }
    }

    struct MockPresencePort;

    #[async_trait]
    impl UserPresencePort for MockPresencePort {
        async fn touch_active(&self, _user_id: Uuid) -> Result<(), PresenceError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn join_room_use_case_creates_membership_and_publishes_event() {
        let use_case = JoinRoomUseCase::new(
            Arc::new(MockMembershipRepository),
            Arc::new(MockEventPublisher),
            Arc::new(MockPresencePort),
        );

        let room_id = Uuid::new_v4();
        let user_id = Uuid::new_v4();

        let membership = use_case
            .execute(JoinRoomRequest { room_id, user_id })
            .await
            .expect("join should succeed");

        assert_eq!(membership.room_id, room_id);
        assert_eq!(membership.user_id, user_id);
    }
}
