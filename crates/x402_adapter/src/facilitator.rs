use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use crate::{
    PaymentReceipt, PaymentRequirements, PaymentVerification, Settlement, SupportedResponse,
    X402Error, X402Provider,
};

/// PayAI facilitator client (candidate). Always call `/supported` before enabling methods.
pub struct PayAiFacilitator {
    pub base_url: String,
    pub network: String,
    pub scheme: String,
    pub client: reqwest::Client,
    pub enabled: bool,
}

impl PayAiFacilitator {
    pub fn new(
        base_url: impl Into<String>,
        network: impl Into<String>,
        scheme: impl Into<String>,
    ) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            network: network.into(),
            scheme: scheme.into(),
            client: reqwest::Client::new(),
            enabled: false,
        }
    }

    /// Probe facilitator and enable only if reachable. Does not invent support.
    pub async fn probe_and_configure(&mut self) -> Result<SupportedResponse, X402Error> {
        let supported = self.supported().await?;
        self.enabled = true;
        tracing::info!(url = %self.base_url, "PayAI facilitator /supported reachable");
        Ok(supported)
    }
}

#[async_trait]
impl X402Provider for PayAiFacilitator {
    fn version(&self) -> &str {
        "2"
    }

    async fn supported(&self) -> Result<SupportedResponse, X402Error> {
        let url = format!("{}/supported", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| X402Error::Unreachable(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(X402Error::Unreachable(format!("HTTP {}", resp.status())));
        }
        let raw = resp
            .json()
            .await
            .map_err(|e| X402Error::Unreachable(e.to_string()))?;
        Ok(SupportedResponse { raw })
    }

    async fn build_requirements(
        &self,
        resource: &str,
        amount: &str,
        asset: &str,
    ) -> Result<PaymentRequirements, X402Error> {
        if !self.enabled {
            return Err(X402Error::Config(
                "facilitator not enabled — call probe_and_configure after /supported".into(),
            ));
        }
        Ok(PaymentRequirements {
            scheme: self.scheme.clone(),
            network: self.network.clone(),
            amount: amount.to_string(),
            pay_to: String::new(), // must be configured explicitly before production use
            max_timeout_seconds: 300,
            asset: asset.to_string(),
            resource: resource.to_string(),
            description: "API micropayment (x402) — not escrow".into(),
        })
    }

    async fn verify(
        &self,
        _requirements: &PaymentRequirements,
        _payload: &serde_json::Value,
    ) -> Result<PaymentVerification, X402Error> {
        Err(X402Error::Config(
            "verify requires facilitator integration after /supported validation".into(),
        ))
    }

    async fn settle(
        &self,
        _requirements: &PaymentRequirements,
        _payload: &serde_json::Value,
        _idempotency_key: &str,
    ) -> Result<Settlement, X402Error> {
        Err(X402Error::SettlementPending)
    }

    async fn receipt(&self, settlement_id: Uuid) -> Result<PaymentReceipt, X402Error> {
        Ok(PaymentReceipt {
            settlement_id,
            network: self.network.clone(),
            amount: "0".into(),
            asset: String::new(),
            settled_at: Utc::now(),
        })
    }
}
