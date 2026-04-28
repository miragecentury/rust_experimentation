use std::sync::Arc;

use async_trait::async_trait;
use futures::StreamExt;
use redis::AsyncCommands;

use crate::domain::room_events::RoomEvent;
use crate::repositories::room_events::RoomEventRepository;

#[derive(Debug, thiserror::Error)]
pub enum RoomEventPublisherError {
    #[error("publish transport error: {0}")]
    Transport(String),
}

#[async_trait]
pub trait RoomEventPublisher: Send + Sync {
    async fn publish(&self, event: &RoomEvent) -> Result<(), RoomEventPublisherError>;
}

#[derive(Clone)]
pub struct ValkeyRoomEventPublisher {
    client: redis::Client,
}

impl ValkeyRoomEventPublisher {
    pub fn new(client: redis::Client) -> Self {
        Self { client }
    }
}

#[async_trait]
impl RoomEventPublisher for ValkeyRoomEventPublisher {
    async fn publish(&self, event: &RoomEvent) -> Result<(), RoomEventPublisherError> {
        let channel = format!("rooms.{}.events", event.room_id);
        let payload = serde_json::to_string(event)
            .map_err(|error| RoomEventPublisherError::Transport(error.to_string()))?;
        let mut connection = self
            .client
            .get_multiplexed_async_connection()
            .await
            .map_err(|error| RoomEventPublisherError::Transport(error.to_string()))?;
        connection
            .publish::<_, _, ()>(channel, payload)
            .await
            .map_err(|error| RoomEventPublisherError::Transport(error.to_string()))?;
        Ok(())
    }
}

pub fn start_room_event_listener(
    client: redis::Client,
    repository: Arc<dyn RoomEventRepository>,
) -> tokio::task::JoinHandle<()> {
    start_room_event_listener_with_handler(client, repository, None)
}

pub fn start_room_event_listener_with_handler(
    client: redis::Client,
    repository: Arc<dyn RoomEventRepository>,
    handler: Option<Arc<dyn Fn(RoomEvent) + Send + Sync>>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let connection = client.get_async_pubsub().await;
        let mut pubsub = match connection {
            Ok(pubsub) => pubsub,
            Err(error) => {
                tracing::error!(error = %error, "failed to create valkey pubsub client");
                return;
            }
        };

        if let Err(error) = pubsub.psubscribe("rooms.*.events").await {
            tracing::error!(error = %error, "failed to subscribe to room events");
            return;
        }

        let mut stream = pubsub.on_message();
        while let Some(message) = stream.next().await {
            let payload: Result<String, _> = message.get_payload();
            match payload {
                Ok(raw) => {
                    if let Err(error) = handle_room_event_payload(&raw, repository.clone()).await {
                        tracing::error!(error = %error, "failed to persist room event");
                    } else if let Some(handler) = &handler {
                        match serde_json::from_str::<RoomEvent>(&raw) {
                            Ok(event) => handler(event),
                            Err(error) => {
                                tracing::warn!(error = %error, "failed to decode room event for handler")
                            }
                        }
                    }
                }
                Err(error) => tracing::warn!(error = %error, "invalid room event payload"),
            }
        }
    })
}

pub async fn handle_room_event_payload(
    payload: &str,
    repository: Arc<dyn RoomEventRepository>,
) -> Result<(), String> {
    let event = serde_json::from_str::<RoomEvent>(payload).map_err(|error| error.to_string())?;
    repository
        .append(event)
        .await
        .map_err(|error| error.to_string())?;
    Ok(())
}
