use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wallet {
    pub id: Uuid,
    pub user_id: Uuid,
    pub public_key: String,
    pub label: Option<String>,
    pub network: String,
    pub created_at: DateTime<Utc>,
}

impl Wallet {
    pub fn validate(&self) -> DomainResult<()> {
        if self.public_key.trim().is_empty() {
            return Err(DomainError::Validation("public_key required".into()));
        }
        // Never store private keys in domain models.
        Ok(())
    }
}
