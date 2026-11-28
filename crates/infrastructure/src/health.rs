//! Aggregated dependency health (no secrets in payloads).

use serde::Serialize;

use crate::{
    BackupManager, DatabaseManager, DependencyReport, RedisManager, ServiceStatus, StorageConfig,
    SupabaseConfig, UpdateManager,
};

#[derive(Debug, Serialize)]
pub struct HealthSnapshot {
    pub live: bool,
    pub ready: bool,
    pub version: String,
    pub deployment_env: String,
    pub dependencies: Vec<DependencyReport>,
}

pub async fn build_snapshot(
    version: &str,
    deployment_env: &str,
    db: Option<&DatabaseManager>,
    redis: Option<&RedisManager>,
    redis_enabled: bool,
    supabase: &SupabaseConfig,
    storage: &StorageConfig,
    backups: &BackupManager,
    updates: &UpdateManager,
) -> HealthSnapshot {
    let mut dependencies = Vec::new();

    if let Some(db) = db {
        dependencies.push(db.health_report().await);
    } else {
        dependencies.push(DependencyReport {
            name: "neon_postgres".into(),
            status: ServiceStatus::Disconnected,
            latency_ms: None,
            detail: Some("pool not initialized".into()),
        });
    }

    if let Some(redis) = redis {
        dependencies.push(redis.health_report().await);
    } else if redis_enabled {
        dependencies.push(DependencyReport {
            name: "upstash_redis".into(),
            status: ServiceStatus::Disconnected,
            latency_ms: None,
            detail: Some("REDIS_ENABLED=true but connection unavailable".into()),
        });
    } else {
        dependencies.push(DependencyReport {
            name: "upstash_redis".into(),
            status: ServiceStatus::Disabled,
            latency_ms: None,
            detail: Some("REDIS_ENABLED=false".into()),
        });
    }

    dependencies.push(supabase.health_report());
    dependencies.push(storage.health_report());
    dependencies.push(DependencyReport {
        name: "backups".into(),
        status: backups.status(),
        latency_ms: None,
        detail: Some(backups.documented_rpo_rto().0.to_string()),
    });
    dependencies.push(DependencyReport {
        name: "update_manager".into(),
        status: if updates.enabled {
            ServiceStatus::Connected
        } else {
            ServiceStatus::Disabled
        },
        latency_ms: None,
        detail: Some(format!("version={}", updates.current_version)),
    });

    let db_ok = dependencies
        .iter()
        .find(|d| d.name == "neon_postgres")
        .map(|d| d.status == ServiceStatus::Connected)
        .unwrap_or(false);

    HealthSnapshot {
        live: true,
        ready: db_ok,
        version: version.to_string(),
        deployment_env: deployment_env.to_string(),
        dependencies,
    }
}
