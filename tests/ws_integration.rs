use axum::extract::ws::Message;
use jsonwebtoken::{encode, EncodingKey, Header};
use rust_experimentation::api::ws::protocol::{WsClientCommand, WsServerEvent};
use rust_experimentation::domain::room_events::RoomEvent;
use rust_experimentation::infrastructure::ws_hub::WsHub;
use rust_experimentation::security::jwt::{JwtClaims, JwtError, JwtValidator};
use tokio::sync::mpsc;
use uuid::Uuid;

#[test]
fn jwt_validator_accepts_valid_token() {
    let secret = "test-secret";
    let user_id = Uuid::new_v4();
    let token = encode(
        &Header::default(),
        &JwtClaims {
            sub: user_id.to_string(),
            exp: 4_000_000_000,
            iat: None,
            iss: None,
            aud: None,
        },
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .expect("token should encode");

    let validator = JwtValidator::from_secret(secret, None, None);
    let parsed = validator
        .validate_bearer(Some(&format!("Bearer {token}")))
        .expect("token should validate");
    assert_eq!(parsed, user_id);
}

#[test]
fn jwt_validator_rejects_missing_token() {
    let validator = JwtValidator::from_secret("test-secret", None, None);
    let result = validator.validate_bearer(None);
    assert!(matches!(result, Err(JwtError::MissingToken)));
}

#[test]
fn ws_protocol_roundtrip() {
    let cmd = WsClientCommand::SendMessage {
        room_id: Uuid::new_v4(),
        message: "hello".to_string(),
    };
    let encoded = serde_json::to_string(&cmd).expect("serialize command");
    let decoded: WsClientCommand = serde_json::from_str(&encoded).expect("deserialize command");
    assert!(matches!(decoded, WsClientCommand::SendMessage { .. }));

    let server_event = WsServerEvent::Ack {
        action: "ok".to_string(),
    };
    let payload = serde_json::to_string(&server_event).expect("serialize event");
    let decoded_event: WsServerEvent = serde_json::from_str(&payload).expect("deserialize event");
    assert!(matches!(decoded_event, WsServerEvent::Ack { .. }));
}

#[tokio::test]
async fn ws_hub_fanout_sends_message_to_subscribed_session() {
    let hub = WsHub::default();
    let session_id = Uuid::new_v4();
    let room_id = Uuid::new_v4();
    let user_id = Uuid::new_v4();

    hub.register_session(session_id).await;
    let (tx, mut rx) = mpsc::unbounded_channel::<Message>();
    hub.subscribe(session_id, room_id, tx).await;

    let event = RoomEvent::message_sent(room_id, user_id, "ws message".to_string());
    hub.publish_event(&event).await;

    let msg = rx.recv().await.expect("fanout should deliver message");
    let text = match msg {
        Message::Text(text) => text.to_string(),
        _ => panic!("expected text message"),
    };
    let parsed: RoomEvent = serde_json::from_str(&text).expect("event JSON should be valid");
    assert_eq!(parsed.room_id, room_id);
    assert_eq!(parsed.event_type, "message_sent");
}
