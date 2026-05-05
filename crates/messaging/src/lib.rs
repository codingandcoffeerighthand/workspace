use async_nats::{Client, Message};
use anyhow::Result;
use futures::StreamExt;
use tracing::{error, info, instrument};

pub struct NatsClient {
    client: Client,
}

impl NatsClient {
    pub async fn connect(url: &str) -> Result<Self> {
        let client = async_nats::connect(url).await?;
        info!(url, "Connected to NATS");
        Ok(Self { client })
    }

    /// Publish raw bytes.
    #[instrument(skip(self, payload), fields(subject = %subject))]
    pub async fn publish(&self, subject: &str, payload: Vec<u8>) -> Result<()> {
        self.client
            .publish(subject.to_string(), payload.into())
            .await?;
        Ok(())
    }

    /// Publish a JSON-serialisable value.
    pub async fn publish_json<T: serde::Serialize>(
        &self,
        subject: &str,
        data: &T,
    ) -> Result<()> {
        let payload = serde_json::to_vec(data)?;
        self.publish(subject, payload).await
    }

    /// Subscribe and dispatch messages to an async handler.
    /// The handler is spawned on a Tokio task and runs until the subject is
    /// drained or the client disconnects.
    pub async fn subscribe<F, Fut>(&self, subject: &str, handler: F) -> Result<()>
    where
        F: Fn(Message) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = ()> + Send,
    {
        let subject_owned = subject.to_string();
        let mut sub = self.client.subscribe(subject_owned.clone()).await?;
        info!(subject = %subject_owned, "NATS subscription active");

        tokio::spawn(async move {
            while let Some(msg) = sub.next().await {
                handler(msg).await;
            }
            error!(subject = %subject_owned, "NATS subscription stream ended");
        });

        Ok(())
    }

    /// Request / reply pattern.
    #[instrument(skip(self, payload))]
    pub async fn request(&self, subject: &str, payload: Vec<u8>) -> Result<Message> {
        let msg = self
            .client
            .request(subject.to_string(), payload.into())
            .await?;
        Ok(msg)
    }
}
