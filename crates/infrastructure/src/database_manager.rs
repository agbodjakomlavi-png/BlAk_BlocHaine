//! Neon PostgreSQL manager — primary writable application database.

use std::time::{Duration, Instant};

use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, Row};

use crate::{DependencyReport, ServiceStatus};

#[derive(Debug, thiserror::Error)]
pub enum InfraError {
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
    #[error("configuration: {0}")]
    Config(String),
    #[error("identity mismatch: expected database `{expected}`, got `{got}`")]
    IdentityMismatch { expected: String, got: String },
    #[error("redis: {0}")]
    Redis(String),
    #[error("storage: {0}")]
    Storage(String),
    #[error("disabled: {0}")]
    Disabled(String),
}

pub async fn connect(database_url: &str) -> Result<PgPool, InfraError> {
    if database_url.trim().is_empty() {
        return Err(InfraError::Config("DATABASE_URL is empty".into()));
    }
    if database_url.contains("[YOUR-DATABASE-PASSWORD]") {
        return Err(InfraError::Config(
            "refusing placeholder database password".into(),
        ));
    }
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(10))
        .idle_timeout(Duration::from_secs(60))
        .connect(database_url)
        .await?;
    Ok(pool)
}

pub async fn ping(pool: &PgPool) -> Result<(), InfraError> {
    sqlx::query("SELECT 1").execute(pool).await?;
    Ok(())
}

#[derive(Debug, Clone)]
pub struct DatabaseManager {
    pub pool: PgPool,
    pub expected_database_name: String,
}

impl DatabaseManager {
    pub async fn connect_pooled(
        database_url: &str,
        expected_database_name: &str,
    ) -> Result<Self, InfraError> {
        let pool = connect(database_url).await?;
        let mgr = Self {
            pool,
            expected_database_name: expected_database_name.to_string(),
        };
        mgr.verify_identity().await?;
        Ok(mgr)
    }

    pub async fn connect_direct(
        database_url_direct: &str,
        expected_database_name: &str,
    ) -> Result<Self, InfraError> {
        if database_url_direct.trim().is_empty() {
            return Err(InfraError::Config(
                "DATABASE_URL_DIRECT is empty — set the non-pooler URL from Neon Console for migrations"
                    .into(),
            ));
        }
        Self::connect_pooled(database_url_direct, expected_database_name).await
    }

    pub async fn verify_identity(&self) -> Result<String, InfraError> {
        let row = sqlx::query("SELECT current_database() AS name")
            .fetch_one(&self.pool)
            .await?;
        let name: String = row.try_get("name")?;
        if !self.expected_database_name.is_empty()
            && !name.eq_ignore_ascii_case(&self.expected_database_name)
        {
            return Err(InfraError::IdentityMismatch {
                expected: self.expected_database_name.clone(),
                got: name,
            });
        }
        Ok(name)
    }

    pub async fn health_report(&self) -> DependencyReport {
        let start = Instant::now();
        match ping(&self.pool).await {
            Ok(()) => DependencyReport {
                name: "neon_postgres".into(),
                status: ServiceStatus::Connected,
                latency_ms: Some(start.elapsed().as_millis() as u64),
                detail: Some(format!("database={}", self.expected_database_name)),
            },
            Err(e) => DependencyReport {
                name: "neon_postgres".into(),
                status: ServiceStatus::Error,
                latency_ms: Some(start.elapsed().as_millis() as u64),
                detail: Some(e.to_string()),
            },
        }
    }
}
