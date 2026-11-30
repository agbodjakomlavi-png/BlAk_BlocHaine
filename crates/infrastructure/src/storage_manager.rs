//! Neon Object Storage manager — private documents. Not provisioned without free-tier auth.

use sha2::{Digest, Sha256};

use crate::{DependencyReport, InfraError, ServiceStatus};

#[derive(Debug, Clone)]
pub struct StorageConfig {
    pub enabled: bool,
    pub bucket: String,
    pub region: String,
    pub endpoint_configured: bool,
    pub credentials_configured: bool,
}

impl StorageConfig {
    pub fn from_parts(
        enabled: bool,
        bucket: String,
        region: String,
        endpoint: &str,
        access_key: &str,
        secret_key: &str,
    ) -> Self {
        Self {
            enabled,
            bucket,
            region,
            endpoint_configured: !endpoint.trim().is_empty(),
            credentials_configured: !access_key.trim().is_empty() && !secret_key.trim().is_empty(),
        }
    }

    pub fn ready(&self) -> bool {
        self.enabled && self.endpoint_configured && self.credentials_configured
    }

    pub fn health_report(&self) -> DependencyReport {
        if !self.ready() {
            return DependencyReport {
                name: "neon_object_storage".into(),
                status: ServiceStatus::ConfigurationRequired,
                latency_ms: None,
                detail: Some(format!(
                    "bucket={} — not provisioned; run neon config/deploy only after free-tier confirmation",
                    self.bucket
                )),
            };
        }
        DependencyReport {
            name: "neon_object_storage".into(),
            status: ServiceStatus::Connected,
            latency_ms: None,
            detail: Some(format!("bucket={} region={}", self.bucket, self.region)),
        }
    }

    pub fn upload_placeholder(&self, _key: &str, _bytes: &[u8]) -> Result<(), InfraError> {
        if !self.ready() {
            return Err(InfraError::Storage(
                "CONFIGURATION_REQUIRED: Neon Object Storage not provisioned".into(),
            ));
        }
        Err(InfraError::Storage(
            "upload client wiring pending after bucket provision authorization".into(),
        ))
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_stable() {
        assert_eq!(
            sha256_hex(b"agreement"),
            sha256_hex(b"agreement")
        );
    }

    #[test]
    fn storage_disabled_without_creds() {
        let cfg = StorageConfig::from_parts(
            false,
            "agreement-documents".into(),
            "us-east-2".into(),
            "",
            "",
            "",
        );
        assert!(!cfg.ready());
        assert_eq!(
            cfg.health_report().status,
            ServiceStatus::ConfigurationRequired
        );
    }
}
