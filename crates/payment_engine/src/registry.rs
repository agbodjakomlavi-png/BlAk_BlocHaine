use std::collections::HashMap;

use crate::PaymentMethod;

/// Partner registry by country. Entries require verified documentation before activation.
#[derive(Debug, Default)]
pub struct PartnerRegistry {
    by_country: HashMap<String, Vec<PaymentMethod>>,
}

impl PartnerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_verified(&mut self, country: &str, method: PaymentMethod) {
        if !method.verified_docs {
            tracing::warn!(
                country,
                method = %method.code,
                "refusing to register unverified payment method"
            );
            return;
        }
        self.by_country
            .entry(country.to_uppercase())
            .or_default()
            .push(method);
    }

    pub fn for_country(&self, country: &str) -> &[PaymentMethod] {
        self.by_country
            .get(&country.to_uppercase())
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }
}
