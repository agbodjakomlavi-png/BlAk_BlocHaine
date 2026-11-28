use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::errors::ApiError;
use ai_engine::{AiProvider, MockAiProvider, StructureRequest};

#[derive(Debug, Deserialize)]
pub struct StructureBody {
    pub raw_text: String,
    pub language: Option<String>,
}

pub async fn structure(Json(body): Json<StructureBody>) -> Result<Json<Value>, ApiError> {
    let provider = MockAiProvider;
    let req = StructureRequest {
        raw_text: body.raw_text,
        language: body.language.unwrap_or_else(|| "en".into()),
    };
    let draft = provider
        .structure_agreement(&req)
        .await
        .map_err(|e| ApiError::new(axum::http::StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(json!({
        "draft": draft,
        "provisional": true,
        "note": "AI output requires user validation; amounts are never invented"
    })))
}
