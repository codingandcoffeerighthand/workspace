use actix_ws::Session;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Thin wrapper around an actix-ws Session that can be cloned and shared.
#[derive(Clone)]
pub struct WsSession {
    pub inner: Arc<Mutex<Session>>,
}

impl WsSession {
    pub fn new(session: Session) -> Self {
        Self { inner: Arc::new(Mutex::new(session)) }
    }

    pub async fn text(&self, msg: impl Into<String>) -> Result<(), Box<dyn std::error::Error>> {
        self.inner.lock().await.text(msg.into()).await?;
        Ok(())
    }

    pub async fn close(self) -> Result<(), Box<dyn std::error::Error>> {
        let mutex = Arc::try_unwrap(self.inner).map_err(|_| "Cannot close: multiple references exist")?;
        let session = mutex.into_inner();
        session.close(None).await?;
        Ok(())
    }
}
