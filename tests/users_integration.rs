use std::sync::Arc;

use rust_experimentation::repositories::users::MongoUserRepository;
use rust_experimentation::usecases::users::create::{CreateUserRequest, UserUseCaseError};
use rust_experimentation::usecases::users::delete::DeleteUserRequest;
use rust_experimentation::usecases::users::search::SearchUsersRequest;
use rust_experimentation::usecases::users::update::UpdateUserRequest;
use rust_experimentation::usecases::users::{
    CreateUserUseCaseBuilder, DeleteUserUseCaseBuilder, SearchUsersUseCaseBuilder,
    UpdateUserUseCaseBuilder,
};
use testcontainers::runners::AsyncRunner;
use testcontainers_modules::mongo::Mongo;
use uuid::Uuid;

#[tokio::test]
async fn users_repository_end_to_end_with_mongodb_container() {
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
    let db_name = format!("users_test_{}", Uuid::new_v4());
    let db = client.database(&db_name);

    let repository = Arc::new(MongoUserRepository::new(db.clone()));
    let create_use_case_builder = CreateUserUseCaseBuilder::new(repository.clone());
    let update_use_case_builder = UpdateUserUseCaseBuilder::new(repository.clone());
    let search_use_case_builder = SearchUsersUseCaseBuilder::new(repository.clone());
    let delete_use_case_builder = DeleteUserUseCaseBuilder::new(repository);

    let created = create_use_case_builder
        .build()
        .execute(CreateUserRequest {
            username: "alice".to_string(),
            last_ip: "127.0.0.1".to_string(),
        })
        .await
        .expect("user creation should succeed");
    assert_eq!(created.username, "alice");
    assert_eq!(created.last_ip, "127.0.0.1");

    let duplicate_error = create_use_case_builder
        .build()
        .execute(CreateUserRequest {
            username: "alice".to_string(),
            last_ip: "127.0.0.2".to_string(),
        })
        .await
        .expect_err("duplicate username should fail");
    assert!(matches!(
        duplicate_error,
        UserUseCaseError::Repository(
            rust_experimentation::repositories::users::UserRepositoryError::DuplicateUsername
        )
    ));

    let invalid_ip_error = create_use_case_builder
        .build()
        .execute(CreateUserRequest {
            username: "bob".to_string(),
            last_ip: "999.999.999.999".to_string(),
        })
        .await
        .expect_err("invalid ip should fail");
    assert!(matches!(invalid_ip_error, UserUseCaseError::Validation(_)));

    let updated = update_use_case_builder
        .build()
        .execute(UpdateUserRequest {
            id: created.id,
            username: "alice-new".to_string(),
            last_ip: "2001:0db8::1".to_string(),
        })
        .await
        .expect("user update should succeed");
    assert_eq!(updated.username, "alice-new");
    assert_eq!(updated.last_ip, "2001:db8::1");

    let page = search_use_case_builder
        .build()
        .execute(SearchUsersRequest {
            id: Some(created.id),
            username: None,
            include_deleted: false,
            page: Some(1),
            page_size: Some(10),
        })
        .await
        .expect("search should succeed");
    assert_eq!(page.total, 1);
    assert_eq!(page.users.len(), 1);
    assert_eq!(page.users[0].last_ip, "2001:db8::1");

    delete_use_case_builder
        .build()
        .execute(DeleteUserRequest { id: created.id })
        .await
        .expect("delete should succeed");

    let after_delete = search_use_case_builder
        .build()
        .execute(SearchUsersRequest {
            id: Some(created.id),
            username: None,
            include_deleted: false,
            page: Some(1),
            page_size: Some(10),
        })
        .await
        .expect("search should succeed");
    assert_eq!(after_delete.total, 0);
    assert!(after_delete.users.is_empty());

    client
        .database(&db_name)
        .drop()
        .await
        .expect("drop test database should succeed");
}
