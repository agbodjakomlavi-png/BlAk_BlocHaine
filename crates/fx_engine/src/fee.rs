use crate::FxEngineError;

pub struct FeeCalculation;

impl FeeCalculation {
    pub fn bps(notional_minor: i64, fee_bps: u32) -> Result<i64, FxEngineError> {
        if fee_bps > 10_000 {
            return Err(FxEngineError::Rejected("fee_bps > 10000".into()));
        }
        notional_minor
            .checked_mul(fee_bps as i64)
            .and_then(|v| v.checked_div(10_000))
            .ok_or_else(|| FxEngineError::Rejected("fee overflow".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_percent() {
        assert_eq!(FeeCalculation::bps(10_000, 100).unwrap(), 100);
    }
}
