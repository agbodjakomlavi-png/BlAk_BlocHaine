use axum::Json;
use serde_json::{json, Value};

pub async fn list() -> Json<Value> {
    Json(json!({
        "transactions": [],
        "provisional": true,
        "note": "No chain indexer data yet — empty list is intentional"
    }))
}
