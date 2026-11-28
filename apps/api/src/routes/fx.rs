use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::errors::ApiError;

#[derive(Debug, Deserialize)]
pub struct FxQuoteRequest {
    pub from_currency: String,
    pub to_asset_mint: String,
    pub amount_minor: i64,
}

pub async fn quote(Json(body): Json<FxQuoteRequest>) -> Result<Json<Value>, ApiError> {
    // Never invent FX rates.
    Ok(Json(json!({
        "provisional": true,
        "error": "FX provider not configured — refusing to invent a rate",
        "request": {
            "from_currency": body.from_currency,
            "to_asset_mint": body.to_asset_mint,
            "amount_minor": body.amount_minor
        },
        "status": StatusCode::SERVICE_UNAVAILABLE.as_u16()
    })))
}
