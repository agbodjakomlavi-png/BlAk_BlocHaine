use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::errors::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateAgreementRequest {
    pub title: String,
    pub description: String,
    pub reference_currency: String,
    pub amount_minor: i64,
    pub scale: Option<u8>,
    pub client_id: Option<Uuid>,
}

pub async fn create(
    State(_state): State<AppState>,
    Json(body): Json<CreateAgreementRequest>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let currency = domain::CurrencyCode::new(body.reference_currency)?;
    let client_id = body.client_id.unwrap_or_else(Uuid::new_v4);
    let agreement = application::AgreementService::create_agreement(
        body.title,
        body.description,
        currency,
        body.amount_minor,
        body.scale.unwrap_or(2),
        client_id,
    )
    .map_err(|e| ApiError::new(StatusCode::BAD_REQUEST, e.to_string()))?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "agreement": agreement,
            "provisional": true,
            "note": "Persisted storage requires PostgreSQL migration apply — in-memory response only"
        })),
    ))
}

pub async fn get(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    Err(ApiError::provisional(
        StatusCode::NOT_FOUND,
        format!("agreement {id} not persisted yet — foundation phase"),
    ))
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct AcceptRequest {
    pub user_id: Uuid,
    pub expected_version: u32,
}

pub async fn accept(
    Path(id): Path<Uuid>,
    Json(_body): Json<AcceptRequest>,
) -> Result<Json<Value>, ApiError> {
    Err(ApiError::provisional(
        StatusCode::NOT_IMPLEMENTED,
        format!("accept for {id} prepared — persistence pending"),
    ))
}

pub async fn verify(Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({
        "agreement_id": id,
        "verified": false,
        "provisional": true,
        "note": "Integrity verification endpoint scaffolded; provide terms + expected hash to enable"
    })))
}

pub async fn deliver(Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Err(ApiError::provisional(
        StatusCode::NOT_IMPLEMENTED,
        format!("delivery for {id} not enabled until escrow checks are complete"),
    ))
}
