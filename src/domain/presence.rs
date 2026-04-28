use async_trait::async_trait;
use uuid::Uuid;

#[async_trait]
pub trait UserPresencePort: Send + Sync {
    async fn touch_active(&self, _user_id: Uuid) -> Result<(), PresenceError>;
}

#[derive(Debug, thiserror::Error)]
pub enum PresenceError {
    #[error("presence provider unavailable")]
    ProviderUnavailable,
}

#[derive(Clone, Default)]
pub struct NoopUserPresencePort;

#[async_trait]
impl UserPresencePort for NoopUserPresencePort {
    async fn touch_active(&self, _user_id: Uuid) -> Result<(), PresenceError> {
        Ok(())
    }
}
