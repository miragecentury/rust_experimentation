use std::sync::Arc;

use rust_experimentation::repositories::rooms::MongoRoomRepository;
use rust_experimentation::usecases::rooms::create::CreateRoomRequest;
use rust_experimentation::usecases::rooms::delete::DeleteRoomRequest;
use rust_experimentation::usecases::rooms::search::SearchRoomsRequest;
use rust_experimentation::usecases::rooms::update::UpdateRoomRequest;
use rust_experimentation::usecases::rooms::{
    CreateRoomUseCaseBuilder, DeleteRoomUseCaseBuilder, SearchRoomsUseCaseBuilder,
    UpdateRoomUseCaseBuilder,
};
use testcontainers::runners::AsyncRunner;
use testcontainers_modules::mongo::Mongo;
use uuid::Uuid;

#[tokio::test]
async fn rooms_repository_end_to_end_with_mongodb_container() {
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
    let db_name = format!("rooms_test_{}", Uuid::new_v4());
    let db = client.database(&db_name);

    let repository = Arc::new(MongoRoomRepository::new(db.clone()));
    let create_use_case_builder = CreateRoomUseCaseBuilder::new(repository.clone());
    let update_use_case_builder = UpdateRoomUseCaseBuilder::new(repository.clone());
    let search_use_case_builder = SearchRoomsUseCaseBuilder::new(repository.clone());
    let delete_use_case_builder = DeleteRoomUseCaseBuilder::new(repository);

    let created = create_use_case_builder
        .build()
        .execute(CreateRoomRequest {
            title: "Room A".to_string(),
            description: "Initial description".to_string(),
        })
        .await
        .expect("room creation should succeed");
    assert_eq!(created.title, "Room A");

    let updated = update_use_case_builder
        .build()
        .execute(UpdateRoomRequest {
            id: created.id,
            title: "Room A+".to_string(),
            description: "Updated description".to_string(),
        })
        .await
        .expect("room update should succeed");
    assert_eq!(updated.title, "Room A+");

    let page = search_use_case_builder
        .build()
        .execute(SearchRoomsRequest {
            id: Some(created.id),
            title: None,
            description: None,
            include_deleted: false,
            page: Some(1),
            page_size: Some(10),
        })
        .await
        .expect("search should succeed");
    assert_eq!(page.total, 1);
    assert_eq!(page.rooms.len(), 1);

    delete_use_case_builder
        .build()
        .execute(DeleteRoomRequest { id: created.id })
        .await
        .expect("delete should succeed");

    let after_delete = search_use_case_builder
        .build()
        .execute(SearchRoomsRequest {
            id: Some(created.id),
            title: None,
            description: None,
            include_deleted: false,
            page: Some(1),
            page_size: Some(10),
        })
        .await
        .expect("search should succeed");
    assert_eq!(after_delete.total, 0);
    assert!(after_delete.rooms.is_empty());

    client
        .database(&db_name)
        .drop()
        .await
        .expect("drop test database should succeed");
}
