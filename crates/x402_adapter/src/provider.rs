use async_trait::async_trait;

use crate::{
    PaymentReceipt, PaymentRequirements, PaymentVerification, Settlement, SupportedResponse,
};

#[derive(Debug, thiserror::Error)]
pub enum X402Error {
    #[error("facilitator unreachable: {0}")]
    Unreachable(String),
    #[error("method not supported: {0}")]
    Unsupported(String),
    #[error("verification failed: {0}")]
    Verification(String),
    #[error("settlement pending")]
    SettlementPending,
    #[error("configuration: {0}")]
    Config(String),
}

#[async_trait]
pub trait X402Provider: Send + Sync {
    fn version(&self) -> &str;
    async fn supported(&self) -> Result<SupportedResponse, X402Error>;
    async fn build_requirements(
        &self,
        resource: &str,
        amount: &str,
        asset: &str,
    ) -> Result<PaymentRequirements, X402Error>;
    async fn verify(
        &self,
        requirements: &PaymentRequirements,
        payload: &serde_json::Value,
    ) -> Result<PaymentVerification, X402Error>;
    async fn settle(
        &self,
        requirements: &PaymentRequirements,
        payload: &serde_json::Value,
        idempotency_key: &str,
    ) -> Result<Settlement, X402Error>;
    async fn receipt(&self, settlement_id: uuid::Uuid) -> Result<PaymentReceipt, X402Error>;
}
