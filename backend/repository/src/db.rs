use sqlx::postgres::{PgPool, PgPoolOptions};
use std::sync::Arc;
use tracing::info;

#[derive(Clone)]
pub struct Database {
    pub pool: Arc<PgPool>,
}

impl Database {
    pub async fn new(database_url: &str, max_connections: u32) -> Self {
        let pool = PgPoolOptions::new()
            .max_connections(max_connections)
            .connect(database_url)
            .await
            .expect("Failed to create database pool");
        info!("Database connected successfully");
        Self { pool: Arc::new(pool) }
    }

    pub async fn run_migrations(&self) -> Result<(), sqlx::Error> {
        sqlx::query(include_str!("../../migrations/001_initial.sql"))
            .execute(&*self.pool)
            .await?;
        info!("Database migrations completed");
        Ok(())
    }
}
