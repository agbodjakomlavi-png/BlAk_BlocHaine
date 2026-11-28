use std::collections::HashMap;

use domain::{Currency, CurrencyCode, CurrencyStatus, DomainError, DomainResult, RoundingMode};

#[derive(Debug, Default, Clone)]
pub struct CurrencyCatalog {
    by_alpha: HashMap<String, Currency>,
}

impl CurrencyCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, currency: Currency) -> DomainResult<()> {
        currency.validate()?;
        self.by_alpha
            .insert(currency.alphabetic_code.as_str().to_string(), currency);
        Ok(())
    }

    pub fn get(&self, code: &str) -> Option<&Currency> {
        self.by_alpha.get(&code.to_uppercase())
    }

    pub fn list_active(&self) -> Vec<&Currency> {
        self.by_alpha
            .values()
            .filter(|c| c.status == CurrencyStatus::Active)
            .collect()
    }

    pub fn require(&self, code: &str) -> DomainResult<&Currency> {
        self.get(code)
            .ok_or_else(|| DomainError::NotFound(format!("currency {code}")))
    }

    /// Minimal bootstrap for local development — not a complete ISO set.
    pub fn bootstrap_minimal() -> DomainResult<Self> {
        let mut cat = Self::new();
        for (alpha, num, name, minor) in [
            ("USD", "840", "US Dollar", 2u8),
            ("EUR", "978", "Euro", 2),
            ("GBP", "826", "Pound Sterling", 2),
            ("XOF", "952", "CFA Franc BCEAO", 0),
            ("XAF", "950", "CFA Franc BEAC", 0),
            ("JPY", "392", "Yen", 0),
        ] {
            cat.insert(Currency {
                alphabetic_code: CurrencyCode::new(alpha)?,
                numeric_code: num.into(),
                official_name: name.into(),
                minor_units: minor,
                status: CurrencyStatus::Active,
                rounding: RoundingMode::HalfEven,
            })?;
        }
        Ok(cat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bootstrap_contains_usd() {
        let cat = CurrencyCatalog::bootstrap_minimal().unwrap();
        assert_eq!(cat.require("USD").unwrap().minor_units, 2);
        assert_eq!(cat.require("xof").unwrap().minor_units, 0);
    }
}
