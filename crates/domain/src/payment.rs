use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{DomainError, DomainResult, Money};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Created,
    Pending,
    Authorized,
    Settled,
    Failed,
    Cancelled,
    Reconciled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethodCategory {
    Card,
    Bank,
    MobileMoney,
    DigitalWallet,
    Stablecoin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Payment {
    pub id: Uuid,
    pub agreement_id: Option<Uuid>,
    pub amount: Money,
    pub status: PaymentStatus,
    pub method_category: PaymentMethodCategory,
    pub provider_code: String,
    pub external_ref: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Payment {
    pub fn validate(&self) -> DomainResult<()> {
        if self.provider_code.trim().is_empty() {
            return Err(DomainError::Validation("provider_code required".into()));
        }
        Ok(())
    }
}
