use redis::aio::ConnectionManager;
use redis::Client;
use tracing::info;

#[derive(Clone)]
pub struct Cache {
    pub manager: ConnectionManager,
}

impl Cache {
    pub async fn new(redis_url: &str) -> Self {
        let client = Client::open(redis_url).expect("Failed to create Redis client");
        let manager = ConnectionManager::new(client)
            .await
            .expect("Failed to create Redis connection manager");
        info!("Redis connected successfully");
        Self { manager }
    }

    pub async fn get(&self, key: &str) -> Result<Option<String>, redis::RedisError> {
        redis::cmd("GET").arg(key).query_async(&mut self.manager.clone()).await
    }

    pub async fn set(&self, key: &str, value: &str, expiry: Option<u64>) -> Result<(), redis::RedisError> {
        let mut cmd = redis::cmd("SET");
        cmd.arg(key).arg(value);
        if let Some(seconds) = expiry {
            cmd.arg("EX").arg(seconds);
        }
        cmd.query_async(&mut self.manager.clone()).await
    }

    pub async fn delete(&self, key: &str) -> Result<(), redis::RedisError> {
        redis::cmd("DEL").arg(key).query_async(&mut self.manager.clone()).await
    }

    pub async fn exists(&self, key: &str) -> Result<bool, redis::RedisError> {
        redis::cmd("EXISTS").arg(key).query_async(&mut self.manager.clone()).await
    }
}
