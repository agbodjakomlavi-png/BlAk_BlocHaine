use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::{CurrencyCode, DomainError, DomainResult};

/// Exact monetary amount. Prefer minor units for settlement assets;
/// use Decimal for display and FX intermediate calculations with explicit scale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    /// Amount in minor units (e.g. cents) when `scale` matches ISO minor units.
    pub amount_minor: i64,
    pub currency: CurrencyCode,
    /// Number of decimal places for this amount representation.
    pub scale: u8,
}

impl Money {
    pub fn new(amount_minor: i64, currency: CurrencyCode, scale: u8) -> DomainResult<Self> {
        if amount_minor < 0 {
            return Err(DomainError::NonPositiveAmount);
        }
        Ok(Self {
            amount_minor,
            currency,
            scale,
        })
    }

    pub fn zero(currency: CurrencyCode, scale: u8) -> Self {
        Self {
            amount_minor: 0,
            currency,
            scale,
        }
    }

    pub fn is_zero(&self) -> bool {
        self.amount_minor == 0
    }

    pub fn to_decimal(&self) -> DomainResult<Decimal> {
        let scale_factor = Decimal::new(1, self.scale as u32);
        Decimal::from(self.amount_minor)
            .checked_mul(scale_factor)
            .ok_or(DomainError::AmountOverflow)
    }

    pub fn checked_add(&self, other: &Money) -> DomainResult<Money> {
        if self.currency != other.currency || self.scale != other.scale {
            return Err(DomainError::CurrencyMismatch {
                expected: self.currency.as_str().to_string(),
                got: other.currency.as_str().to_string(),
            });
        }
        let sum = self
            .amount_minor
            .checked_add(other.amount_minor)
            .ok_or(DomainError::AmountOverflow)?;
        Money::new(sum, self.currency.clone(), self.scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CurrencyCode;

    #[test]
    fn rejects_negative() {
        let c = CurrencyCode::new("USD").unwrap();
        assert!(Money::new(-1, c, 2).is_err());
    }

    #[test]
    fn add_same_currency() {
        let c = CurrencyCode::new("EUR").unwrap();
        let a = Money::new(100, c.clone(), 2).unwrap();
        let b = Money::new(50, c, 2).unwrap();
        assert_eq!(a.checked_add(&b).unwrap().amount_minor, 150);
    }
}
