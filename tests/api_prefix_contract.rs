use rust_experimentation::api::paths;

#[test]
fn api_prefix_contract_paths_are_stable() {
    assert_eq!(paths::API_PREFIX, "/api");
    assert_eq!(paths::API_HEALTH_PATH, "/health");
    assert_eq!(paths::API_ROOMS_PATH, "/rooms");
    assert_eq!(paths::API_USERS_PATH, "/users");
    assert_eq!(paths::API_WS_PATH, "/ws");
}
