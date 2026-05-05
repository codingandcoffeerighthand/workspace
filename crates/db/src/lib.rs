use sqlx::{postgres::PgPoolOptions, PgPool};
use anyhow::Result;

pub mod user_repository;

pub use user_repository::PgUserRepository;

pub async fn create_pool(url: &str, max_connections: u32) -> Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(max_connections)
        .connect(url)
        .await?;
    tracing::info!("Database pool created (max_conn={})", max_connections);
    Ok(pool)
}
