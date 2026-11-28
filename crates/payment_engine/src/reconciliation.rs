use domain::PaymentStatus;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentReconciliation {
    pub payment_id: Uuid,
    pub external_ref: String,
    pub local_status: PaymentStatus,
    pub remote_status: String,
    pub matched: bool,
}
