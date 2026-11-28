use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delivery {
    pub id: Uuid,
    pub agreement_id: Uuid,
    pub agreement_version: u32,
    /// Hash of delivery evidence metadata (off-chain documents stay off-chain).
    pub evidence_hash: String,
    pub notes: Option<String>,
    pub delivered_by: Uuid,
    pub delivered_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
}

impl Delivery {
    pub fn validate(&self) -> DomainResult<()> {
        if self.evidence_hash.trim().is_empty() {
            return Err(DomainError::Validation("evidence_hash required".into()));
        }
        Ok(())
    }
}
