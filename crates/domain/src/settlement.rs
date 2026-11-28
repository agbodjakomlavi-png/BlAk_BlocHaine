use serde::{Deserialize, Serialize};

use crate::{CurrencyCode, DomainError, DomainResult};

/// On-chain settlement asset (distinct from reference fiat currency).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettlementAsset {
    pub symbol: String,
    pub mint: String,
    pub decimals: u8,
    pub network: String,
    pub reference_currency: CurrencyCode,
    pub active: bool,
}

impl SettlementAsset {
    pub fn validate(&self) -> DomainResult<()> {
        if self.mint.trim().is_empty() {
            return Err(DomainError::Validation(
                "settlement mint address required".into(),
            ));
        }
        if self.symbol.trim().is_empty() {
            return Err(DomainError::Validation("symbol required".into()));
        }
        if self.network != "solana-devnet" && self.network != "devnet" {
            return Err(DomainError::Validation(
                "only solana-devnet is enabled in this phase".into(),
            ));
        }
        Ok(())
    }
}
