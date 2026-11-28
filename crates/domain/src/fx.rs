use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{CurrencyCode, DomainError, DomainResult, Money};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FxQuote {
    pub id: Uuid,
    pub from_currency: CurrencyCode,
    pub to_asset_mint: String,
    pub rate: Decimal,
    pub fee_minor: i64,
    pub source: String,
    pub collected_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub final_amount_minor: i64,
    pub input_amount: Money,
}

impl FxQuote {
    pub fn validate(&self, now: DateTime<Utc>) -> DomainResult<()> {
        if self.rate <= Decimal::ZERO {
            return Err(DomainError::Validation(
                "FX rate must be positive — never invent rates".into(),
            ));
        }
        if self.source.trim().is_empty() {
            return Err(DomainError::Validation("FX source required".into()));
        }
        if self.expires_at <= now {
            return Err(DomainError::Validation("FX quote expired".into()));
        }
        if self.to_asset_mint.trim().is_empty() {
            return Err(DomainError::Validation(
                "destination asset mint required".into(),
            ));
        }
        Ok(())
    }
}
