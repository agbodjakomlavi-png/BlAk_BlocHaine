use axum::Json;
use serde_json::{json, Value};

/// Demo info for x402 API micropayments — NOT agreement escrow.
pub async fn demo_paid_info() -> Json<Value> {
    Json(json!({
        "resource": "/api/v1/x402/demo",
        "x402_version": 2,
        "provisional": true,
        "payment_required": true,
        "note": "x402 micropayment flow is separate from escrow vault payments. Facilitator /supported must be queried before enabling settlement.",
        "facilitator_candidate": "https://facilitator.payai.network"
    }))
}
