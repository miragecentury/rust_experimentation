use std::sync::Arc;

use async_trait::async_trait;
use rust_experimentation::domain::presence::NoopUserPresencePort;
use rust_experimentation::domain::room_events::RoomEvent;
use rust_experimentation::infrastructure::valkey::{
    handle_room_event_payload, RoomEventPublisher, RoomEventPublisherError,
};
use rust_experimentation::repositories::room_events::MongoRoomEventRepository;
use rust_experimentation::repositories::room_memberships::{
    MongoRoomMembershipRepository, RoomMembershipRepositoryError,
};
use rust_experimentation::repositories::rooms::MongoRoomRepository;
use rust_experimentation::repositories::users::MongoUserRepository;
use rust_experimentation::usecases::rooms::create::RoomUseCaseError;
use rust_experimentation::usecases::rooms::join::JoinRoomRequest;
use rust_experimentation::usecases::rooms::{CreateRoomUseCaseBuilder, JoinRoomUseCaseBuilder};
use rust_experimentation::usecases::users::{CreateUserUseCaseBuilder, create::CreateUserRequest};
use rust_experimentation::usecases::rooms::create::CreateRoomRequest;
use testcontainers::runners::AsyncRunner;
use testcontainers_modules::mongo::Mongo;
use uuid::Uuid;

#[derive(Clone, Default)]
struct NoopEventPublisher;

#[async_trait]
impl RoomEventPublisher for NoopEventPublisher {
    async fn publish(&self, _event: &RoomEvent) -> Result<(), RoomEventPublisherError> {
        Ok(())
    }
}

#[tokio::test]
async fn join_room_use_case_validates_and_prevents_duplicate_membership() {
    let container = Mongo::default()
        .start()
        .await
        .expect("mongodb container should start");
    let port = container
        .get_host_port_ipv4(27017)
        .await
        .expect("mongodb exposed port should be available");
    let url = format!("mongodb://127.0.0.1:{port}");
    let client = mongodb::Client::with_uri_str(url)
        .await
        .expect("mongodb should be reachable");
    let db_name = format!("rooms_join_test_{}", Uuid::new_v4());
    let db = client.database(&db_name);

    let room_repo = Arc::new(MongoRoomRepository::new(db.clone()));
    let user_repo = Arc::new(MongoUserRepository::new(db.clone()));
    let membership_repo = Arc::new(MongoRoomMembershipRepository::new(db.clone()));

    let room = CreateRoomUseCaseBuilder::new(room_repo)
        .build()
        .execute(CreateRoomRequest {
            title: "Room B".to_string(),
            description: "Join tests".to_string(),
        })
        .await
        .expect("room create should work");
    let user = CreateUserUseCaseBuilder::new(user_repo)
        .build()
        .execute(CreateUserRequest {
            username: "join-user".to_string(),
            last_ip: "127.0.0.1".to_string(),
        })
        .await
        .expect("user create should work");

    let join_use_case = JoinRoomUseCaseBuilder::new(
        membership_repo,
        Arc::new(NoopEventPublisher),
        Arc::new(NoopUserPresencePort),
    )
    .build();

    let joined = join_use_case
        .execute(JoinRoomRequest {
            room_id: room.id,
            user_id: user.id,
        })
        .await
        .expect("first join should succeed");
    assert_eq!(joined.room_id, room.id);
    assert_eq!(joined.user_id, user.id);

    let duplicate = join_use_case
        .execute(JoinRoomRequest {
            room_id: room.id,
            user_id: user.id,
        })
        .await
        .expect_err("second join should fail");
    assert!(matches!(
        duplicate,
        RoomUseCaseError::Membership(RoomMembershipRepositoryError::DuplicateMembership)
    ));
}

#[tokio::test]
async fn listener_payload_handler_persists_event_to_mongodb() {
    let container = Mongo::default()
        .start()
        .await
        .expect("mongodb container should start");
    let port = container
        .get_host_port_ipv4(27017)
        .await
        .expect("mongodb exposed port should be available");
    let url = format!("mongodb://127.0.0.1:{port}");
    let client = mongodb::Client::with_uri_str(url)
        .await
        .expect("mongodb should be reachable");
    let db_name = format!("room_events_test_{}", Uuid::new_v4());
    let db = client.database(&db_name);

    let repo = Arc::new(MongoRoomEventRepository::new(db.clone()));
    let event = RoomEvent::user_joined(Uuid::new_v4(), Uuid::new_v4());
    let payload = serde_json::to_string(&event).expect("event must serialize");
    handle_room_event_payload(&payload, repo)
        .await
        .expect("listener should persist event");

    let count = db
        .collection::<mongodb::bson::Document>("room_events")
        .count_documents(mongodb::bson::doc! {})
        .await
        .expect("count should work");
    assert_eq!(count, 1);
}
