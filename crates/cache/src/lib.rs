use redis::{aio::ConnectionManager, AsyncCommands, Client};
use serde::{de::DeserializeOwned, Serialize};
use anyhow::Result;
use tracing::instrument;

pub struct CacheClient {
    conn: ConnectionManager,
}

impl CacheClient {
    pub async fn new(url: &str) -> Result<Self> {
        let client = Client::open(url)?;
        let conn = ConnectionManager::new(client).await?;
        tracing::info!("Redis connection manager ready");
        Ok(Self { conn })
    }

    #[instrument(skip(self), fields(key = %key))]
    pub async fn get<T: DeserializeOwned>(&mut self, key: &str) -> Result<Option<T>> {
        let val: Option<String> = self.conn.get(key).await?;
        match val {
            Some(s) => Ok(Some(serde_json::from_str(&s)?)),
            None => Ok(None),
        }
    }

    #[instrument(skip(self, value), fields(key = %key, ttl = ttl_secs))]
    pub async fn set<T: Serialize>(&mut self, key: &str, value: &T, ttl_secs: u64) -> Result<()> {
        let s = serde_json::to_string(value)?;
        let _: () = self.conn.set_ex(key, s, ttl_secs).await?;
        Ok(())
    }

    #[instrument(skip(self), fields(key = %key))]
    pub async fn del(&mut self, key: &str) -> Result<()> {
        let _: () = self.conn.del(key).await?;
        Ok(())
    }

    pub async fn exists(&mut self, key: &str) -> Result<bool> {
        let v: bool = self.conn.exists(key).await?;
        Ok(v)
    }
}
