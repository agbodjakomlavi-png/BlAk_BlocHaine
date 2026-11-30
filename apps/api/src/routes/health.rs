use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde_json::{json, Value};

use crate::state::AppState;

pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "agreement_api",
        "cluster": "devnet"
    }))
}

pub async fn live() -> Json<Value> {
    Json(json!({ "live": true }))
}

pub async fn ready(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    let db_ok = if let Some(db) = &state.db {
        infrastructure::ping(&db.pool).await.is_ok()
    } else {
        false
    };
    let status = if db_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(json!({
            "ready": db_ok,
            "database": db_ok,
            "provisional": !db_ok,
            "note": if db_ok { Value::Null } else { json!("Neon not connected — degraded mode") }
        })),
    )
}

pub async fn dependencies(State(state): State<AppState>) -> Json<Value> {
    let snap = infrastructure::build_snapshot(
        &state.config.deployment_version,
        &state.config.deployment_env,
        state.db.as_deref(),
        state.redis.as_deref(),
        state.config.redis_enabled,
        &state.supabase,
        &state.storage,
        &state.backups,
        &state.updates,
    )
    .await;
    Json(json!({
        "live": snap.live,
        "ready": snap.ready,
        "version": snap.version,
        "deployment_env": snap.deployment_env,
        "dependencies": snap.dependencies,
    }))
}

pub async fn version(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "app": state.config.app_name,
        "version": state.config.deployment_version,
        "env": state.config.deployment_env,
        "update_manager": state.config.update_manager_enabled,
    }))
}

pub async fn metrics(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "neon_connected": state.db.is_some(),
        "redis_connected": state.redis.is_some(),
        "supabase_enabled": state.supabase.enabled,
        "storage_ready": state.storage.ready(),
        "note": "High-level gauges only — no secrets, no full connection strings"
    }))
}
