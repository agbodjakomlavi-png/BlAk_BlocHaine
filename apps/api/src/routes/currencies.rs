use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::state::AppState;

pub async fn list(State(state): State<AppState>) -> Json<Value> {
    let items: Vec<_> = state
        .currencies
        .list_active()
        .into_iter()
        .map(|c| {
            json!({
                "alphabetic_code": c.alphabetic_code.as_str(),
                "numeric_code": c.numeric_code,
                "official_name": c.official_name,
                "minor_units": c.minor_units,
            })
        })
        .collect();
    Json(json!({
        "currencies": items,
        "source": "bootstrap_minimal",
        "provisional": true,
        "note": "Replace with SIX/ISO catalog import for production"
    }))
}
