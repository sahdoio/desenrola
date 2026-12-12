//! Fixed-window rate limiting for sensitive routes. Redis in production, so several API
//! processes share the counters; in memory for tests. Both fail open: a limiter error never
//! blocks a request.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use redis::AsyncCommands;
use redis::aio::ConnectionManager;

#[async_trait]
pub trait RateLimiter: Send + Sync {
    /// Counts one hit for `key` and says whether it is still within `limit` per `window`.
    async fn allow(&self, key: &str, limit: u32, window: Duration) -> bool;
}

pub struct RedisRateLimiter {
    connection: ConnectionManager,
}

impl RedisRateLimiter {
    pub async fn connect(url: &str) -> anyhow::Result<RedisRateLimiter> {
        let client = redis::Client::open(url)?;
        let connection = ConnectionManager::new(client).await?;
        Ok(RedisRateLimiter { connection })
    }
}

#[async_trait]
impl RateLimiter for RedisRateLimiter {
    async fn allow(&self, key: &str, limit: u32, window: Duration) -> bool {
        let key = format!("rate:{key}");
        let mut connection = self.connection.clone();

        let hits: u64 = match connection.incr(&key, 1).await {
            Ok(hits) => hits,
            Err(error) => {
                tracing::warn!(%error, "rate limiter unavailable; allowing the request");
                return true;
            }
        };
        if hits == 1 {
            let seconds = window.as_secs().max(1) as i64;
            if let Err(error) = connection.expire::<_, ()>(&key, seconds).await {
                tracing::warn!(%error, "rate limiter could not set the window");
            }
        }

        hits <= u64::from(limit)
    }
}

#[derive(Default)]
pub struct MemoryRateLimiter {
    windows: Mutex<HashMap<String, (u32, Instant)>>,
}

#[async_trait]
impl RateLimiter for MemoryRateLimiter {
    async fn allow(&self, key: &str, limit: u32, window: Duration) -> bool {
        let mut windows = self.windows.lock().expect("rate limiter lock");
        let now = Instant::now();
        let entry = windows.entry(key.to_owned()).or_insert((0, now));
        if now.duration_since(entry.1) >= window {
            *entry = (0, now);
        }
        entry.0 += 1;

        entry.0 <= limit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn memory_limiter_blocks_after_the_limit() {
        let limiter = MemoryRateLimiter::default();
        let window = Duration::from_secs(60);

        assert!(limiter.allow("k", 2, window).await);
        assert!(limiter.allow("k", 2, window).await);
        assert!(!limiter.allow("k", 2, window).await);
        assert!(limiter.allow("other", 2, window).await);
    }
}
