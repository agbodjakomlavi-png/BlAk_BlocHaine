use chrono::{DateTime, Utc};
use domain::{Money, PaymentMethodCategory};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentIntent {
    pub id: Uuid,
    pub amount: Money,
    pub country: String,
    pub category: PaymentMethodCategory,
    pub idempotency_key: String,
    pub created_at: DateTime<Utc>,
}
