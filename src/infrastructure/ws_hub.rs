use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use axum::extract::ws::Message;
use tokio::sync::{mpsc, RwLock};
use uuid::Uuid;

use crate::domain::room_events::RoomEvent;

#[derive(Clone, Default)]
pub struct WsHub {
    inner: Arc<RwLock<HubState>>,
}

#[derive(Default)]
struct HubState {
    room_subscribers: HashMap<Uuid, HashMap<Uuid, mpsc::UnboundedSender<Message>>>,
    session_subscriptions: HashMap<Uuid, HashSet<Uuid>>,
}

impl WsHub {
    pub async fn register_session(&self, session_id: Uuid) {
        let mut state = self.inner.write().await;
        state
            .session_subscriptions
            .entry(session_id)
            .or_insert_with(HashSet::new);
    }

    pub async fn unregister_session(&self, session_id: Uuid) {
        let mut state = self.inner.write().await;
        if let Some(rooms) = state.session_subscriptions.remove(&session_id) {
            for room_id in rooms {
                if let Some(subs) = state.room_subscribers.get_mut(&room_id) {
                    subs.remove(&session_id);
                    if subs.is_empty() {
                        state.room_subscribers.remove(&room_id);
                    }
                }
            }
        }
    }

    pub async fn subscribe(
        &self,
        session_id: Uuid,
        room_id: Uuid,
        tx: mpsc::UnboundedSender<Message>,
    ) {
        let mut state = self.inner.write().await;
        state
            .room_subscribers
            .entry(room_id)
            .or_insert_with(HashMap::new)
            .insert(session_id, tx);
        state
            .session_subscriptions
            .entry(session_id)
            .or_insert_with(HashSet::new)
            .insert(room_id);
    }

    pub async fn unsubscribe(&self, session_id: Uuid, room_id: Uuid) {
        let mut state = self.inner.write().await;
        if let Some(subs) = state.room_subscribers.get_mut(&room_id) {
            subs.remove(&session_id);
            if subs.is_empty() {
                state.room_subscribers.remove(&room_id);
            }
        }
        if let Some(rooms) = state.session_subscriptions.get_mut(&session_id) {
            rooms.remove(&room_id);
        }
    }

    pub async fn publish_event(&self, event: &RoomEvent) {
        let payload = match serde_json::to_string(event) {
            Ok(payload) => payload,
            Err(error) => {
                tracing::warn!(error = %error, "failed to serialize event for websocket fanout");
                return;
            }
        };

        let message = Message::Text(payload.into());
        let subscribers = {
            let state = self.inner.read().await;
            state
                .room_subscribers
                .get(&event.room_id)
                .map(|x| x.values().cloned().collect::<Vec<_>>())
                .unwrap_or_default()
        };

        for tx in subscribers {
            let _ = tx.send(message.clone());
        }
    }
}
