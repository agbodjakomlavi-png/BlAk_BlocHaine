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

pub async fn ready(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    let db_ok = if let Some(pool) = &state.db {
        infrastructure::ping(pool).await.is_ok()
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
            "note": if db_ok { Value::Null } else { json!("database not connected — degraded mode") }
        })),
    )
}
