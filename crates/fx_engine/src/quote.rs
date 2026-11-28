use domain::FxQuote;
use rust_decimal::Decimal;

use crate::{FeeCalculation, FxEngineError};

pub struct CurrencyConversion;

impl CurrencyConversion {
    /// Convert using an already-validated quote. Does not fetch rates.
    pub fn apply(quote: &FxQuote) -> Result<i64, FxEngineError> {
        if quote.rate <= Decimal::ZERO {
            return Err(FxEngineError::Rejected("non-positive rate".into()));
        }
        Ok(quote.final_amount_minor)
    }
}

pub fn calculate_fee_minor(notional_minor: i64, fee_bps: u32) -> Result<i64, FxEngineError> {
    FeeCalculation::bps(notional_minor, fee_bps)
}
