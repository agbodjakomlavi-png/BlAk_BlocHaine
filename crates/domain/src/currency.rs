use serde::{Deserialize, Serialize};

use crate::{DomainError, DomainResult};

/// ISO 4217 alphabetic currency code (3 letters).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CurrencyCode(String);

impl CurrencyCode {
    pub fn new(code: impl Into<String>) -> DomainResult<Self> {
        let code = code.into().to_uppercase();
        if code.len() != 3 || !code.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(DomainError::Validation(format!(
                "invalid ISO 4217 alphabetic code: {code}"
            )));
        }
        Ok(Self(code))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for CurrencyCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurrencyStatus {
    Active,
    Historical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundingMode {
    HalfUp,
    HalfEven,
    Down,
    Up,
}

/// Catalog entry — loaded from official ISO/SIX data, not hardcoded in business logic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Currency {
    pub alphabetic_code: CurrencyCode,
    pub numeric_code: String,
    pub official_name: String,
    pub minor_units: u8,
    pub status: CurrencyStatus,
    pub rounding: RoundingMode,
}

impl Currency {
    pub fn validate(&self) -> DomainResult<()> {
        if self.numeric_code.len() != 3 || !self.numeric_code.chars().all(|c| c.is_ascii_digit()) {
            return Err(DomainError::Validation(
                "numeric_code must be 3 digits".into(),
            ));
        }
        if self.official_name.trim().is_empty() {
            return Err(DomainError::Validation("official_name required".into()));
        }
        Ok(())
    }
}
