//! Upstash Redis manager — temporary cache only. Never stores financial truth.

use std::time::{Duration, Instant};

use redis::aio::ConnectionManager;
use redis::AsyncCommands;

use crate::{DependencyReport, InfraError, ServiceStatus};

pub const SETUP_CHECK_KEY: &str = "agreement-platform:setup-check";
pub const NS_CACHE: &str = "agreement-platform:cache:";
pub const NS_SESSION: &str = "agreement-platform:session:";
pub const NS_RATE_LIMIT: &str = "agreement-platform:rate-limit:";
pub const NS_LOCK: &str = "agreement-platform:lock:";
pub const NS_HEALTH: &str = "agreement-platform:health:";

#[derive(Clone)]
pub struct RedisManager {
    conn: ConnectionManager,
}

impl RedisManager {
    pub async fn connect(redis_url: &str) -> Result<Self, InfraError> {
        if redis_url.trim().is_empty() {
            return Err(InfraError::Config("REDIS_URL is empty".into()));
        }
        // Prefer rediss:// for Upstash TLS. Accept redis:// only if caller opts out of TLS intentionally.
        let client = redis::Client::open(redis_url)
            .map_err(|e| InfraError::Redis(format!("client open failed: {e}")))?;
        let conn = ConnectionManager::new(client)
            .await
            .map_err(|e| InfraError::Redis(format!("connection failed: {e}")))?;
        Ok(Self { conn })
    }

    pub async fn ping(&self) -> Result<String, InfraError> {
        let mut conn = self.conn.clone();
        redis::cmd("PING")
            .query_async::<String>(&mut conn)
            .await
            .map_err(|e| InfraError::Redis(e.to_string()))
    }

    pub async fn set_ex(&self, key: &str, value: &str, ttl_secs: u64) -> Result<(), InfraError> {
        let mut conn = self.conn.clone();
        conn.set_ex::<_, _, ()>(key, value, ttl_secs)
            .await
            .map_err(|e| InfraError::Redis(e.to_string()))
    }

    pub async fn get(&self, key: &str) -> Result<Option<String>, InfraError> {
        let mut conn = self.conn.clone();
        conn.get::<_, Option<String>>(key)
            .await
            .map_err(|e| InfraError::Redis(e.to_string()))
    }

    pub async fn del_exact(&self, key: &str) -> Result<u64, InfraError> {
        // Only delete an explicitly identified key — never FLUSHDB/FLUSHALL.
        let mut conn = self.conn.clone();
        conn.del::<_, u64>(key)
            .await
            .map_err(|e| InfraError::Redis(e.to_string()))
    }

    pub async fn incr(&self, key: &str) -> Result<i64, InfraError> {
        let mut conn = self.conn.clone();
        conn.incr::<_, _, i64>(key, 1)
            .await
            .map_err(|e| InfraError::Redis(e.to_string()))
    }

    /// Diagnostic round-trip on the dedicated setup key with short TTL.
    pub async fn setup_check(&self) -> Result<(), InfraError> {
        let token = uuid::Uuid::new_v4().to_string();
        self.set_ex(SETUP_CHECK_KEY, &token, 30).await?;
        let got = self.get(SETUP_CHECK_KEY).await?;
        if got.as_deref() != Some(token.as_str()) {
            return Err(InfraError::Redis("setup-check value mismatch".into()));
        }
        let _ = self.del_exact(SETUP_CHECK_KEY).await?;
        Ok(())
    }

    pub async fn health_report(&self) -> DependencyReport {
        let start = Instant::now();
        match self.ping().await {
            Ok(_) => DependencyReport {
                name: "upstash_redis".into(),
                status: ServiceStatus::Connected,
                latency_ms: Some(start.elapsed().as_millis() as u64),
                detail: Some("PING ok; cache-only namespace agreement-platform:*".into()),
            },
            Err(e) => DependencyReport {
                name: "upstash_redis".into(),
                status: ServiceStatus::Error,
                latency_ms: Some(start.elapsed().as_millis() as u64),
                detail: Some(e.to_string()),
            },
        }
    }
}

/// Rate-limit fallback when Redis is unavailable: fail closed for security controls.
pub fn rate_limit_fallback_policy() -> &'static str {
    "FAIL_CLOSED: if Redis is unavailable, deny rate-limited requests rather than bypassing protections"
}

pub fn reconnect_hint() -> Duration {
    Duration::from_secs(2)
}
