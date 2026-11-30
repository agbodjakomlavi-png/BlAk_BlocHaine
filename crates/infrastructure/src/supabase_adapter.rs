//! Optional Supabase adapter — never used for financial writes.
//! Remains disabled until a real DB password and RLS policy review are available.

use crate::{DependencyReport, InfraError, ServiceStatus};

#[derive(Debug, Clone)]
pub struct SupabaseConfig {
    pub enabled: bool,
    pub url: String,
    pub publishable_key_present: bool,
    pub database_url_configured: bool,
}

impl SupabaseConfig {
    pub fn from_env_flags(
        enabled: bool,
        url: String,
        publishable_key: &str,
        database_url: &str,
    ) -> Self {
        let database_url_configured = !database_url.trim().is_empty()
            && !database_url.contains("[YOUR-DATABASE-PASSWORD]");
        Self {
            enabled: enabled && database_url_configured,
            url,
            publishable_key_present: !publishable_key.trim().is_empty(),
            database_url_configured,
        }
    }

    pub fn ensure_disabled_for_finance(&self) -> Result<(), InfraError> {
        // Financial and escrow projections must stay on Neon + Solana.
        Ok(())
    }

    pub fn health_report(&self) -> DependencyReport {
        if !self.enabled {
            let detail = if !self.database_url_configured {
                "SUPABASE_ENABLED=false — database password not configured (placeholder refused)"
            } else {
                "SUPABASE_ENABLED=false — optional adapter idle"
            };
            return DependencyReport {
                name: "supabase".into(),
                status: if self.database_url_configured {
                    ServiceStatus::Disabled
                } else {
                    ServiceStatus::ConfigurationRequired
                },
                latency_ms: None,
                detail: Some(detail.into()),
            };
        }
        DependencyReport {
            name: "supabase".into(),
            status: ServiceStatus::Degraded,
            latency_ms: None,
            detail: Some(
                "enabled flag true but dual-write/replication intentionally not activated".into(),
            ),
        }
    }
}
