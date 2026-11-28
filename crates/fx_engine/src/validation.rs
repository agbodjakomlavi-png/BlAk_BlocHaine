use chrono::{DateTime, Utc};
use domain::FxQuote;

use crate::FxEngineError;

pub struct QuoteValidation;

impl QuoteValidation {
    pub fn validate(quote: &FxQuote, now: DateTime<Utc>) -> Result<(), FxEngineError> {
        quote.validate(now).map_err(FxEngineError::from)
    }
}

pub struct QuoteExpiration;

impl QuoteExpiration {
    pub fn is_expired(quote: &FxQuote, now: DateTime<Utc>) -> bool {
        quote.expires_at <= now
    }
}
