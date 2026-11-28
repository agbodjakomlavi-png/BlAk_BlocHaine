use async_trait::async_trait;
use domain::{CurrencyCode, FxQuote, Money};

#[derive(Debug, thiserror::Error)]
pub enum FxEngineError {
    #[error("provider unavailable: {0}")]
    Unavailable(String),
    #[error("quote rejected: {0}")]
    Rejected(String),
    #[error(transparent)]
    Domain(#[from] domain::DomainError),
}

#[async_trait]
pub trait FxProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn quote(
        &self,
        from: &CurrencyCode,
        to_asset_mint: &str,
        amount: &Money,
    ) -> Result<FxQuote, FxEngineError>;
}

/// Placeholder provider that refuses to invent rates.
pub struct MockFxProvider;

#[async_trait]
impl FxProvider for MockFxProvider {
    fn name(&self) -> &str {
        "mock"
    }

    async fn quote(
        &self,
        _from: &CurrencyCode,
        _to_asset_mint: &str,
        _amount: &Money,
    ) -> Result<FxQuote, FxEngineError> {
        Err(FxEngineError::Unavailable(
            "MockFxProvider does not invent FX rates — configure a real provider".into(),
        ))
    }
}
