use async_trait::async_trait;
use domain::{PaymentMethodCategory, PaymentStatus};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::PaymentIntent;

#[derive(Debug, thiserror::Error)]
pub enum PaymentEngineError {
    #[error("provider not available in country {0}")]
    NotAvailable(String),
    #[error("provider not verified: {0}")]
    Unverified(String),
    #[error("operation failed: {0}")]
    Failed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentMethod {
    pub code: String,
    pub category: PaymentMethodCategory,
    pub countries: Vec<String>,
    pub verified_docs: bool,
}

#[async_trait]
pub trait OnRampProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn create_onramp(&self, intent: &PaymentIntent) -> Result<String, PaymentEngineError>;
}

#[async_trait]
pub trait OffRampProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn create_offramp(&self, intent: &PaymentIntent) -> Result<String, PaymentEngineError>;
}

#[async_trait]
pub trait PaymentProvider: Send + Sync {
    fn name(&self) -> &str;
    fn methods(&self) -> &[PaymentMethod];
    async fn create_payment(&self, intent: &PaymentIntent) -> Result<Uuid, PaymentEngineError>;
    async fn status(&self, payment_id: Uuid) -> Result<PaymentStatus, PaymentEngineError>;
}

/// Stub — no provider is declared available without verified documentation.
pub struct UnverifiedStubProvider;

#[async_trait]
impl PaymentProvider for UnverifiedStubProvider {
    fn name(&self) -> &str {
        "unverified_stub"
    }
    fn methods(&self) -> &[PaymentMethod] {
        &[]
    }
    async fn create_payment(&self, _intent: &PaymentIntent) -> Result<Uuid, PaymentEngineError> {
        Err(PaymentEngineError::Unverified(
            "No payment provider verified yet — interfaces only".into(),
        ))
    }
    async fn status(&self, _payment_id: Uuid) -> Result<PaymentStatus, PaymentEngineError> {
        Err(PaymentEngineError::Unverified("stub".into()))
    }
}

#[async_trait]
impl OnRampProvider for UnverifiedStubProvider {
    fn name(&self) -> &str {
        "unverified_stub"
    }
    async fn create_onramp(&self, _intent: &PaymentIntent) -> Result<String, PaymentEngineError> {
        Err(PaymentEngineError::Unverified("stub".into()))
    }
}

#[async_trait]
impl OffRampProvider for UnverifiedStubProvider {
    fn name(&self) -> &str {
        "unverified_stub"
    }
    async fn create_offramp(&self, _intent: &PaymentIntent) -> Result<String, PaymentEngineError> {
        Err(PaymentEngineError::Unverified("stub".into()))
    }
}
