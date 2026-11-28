use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ServiceStatus {
    Connected,
    Disconnected,
    Disabled,
    Degraded,
    ConfigurationRequired,
    QuotaWarning,
    Error,
}

impl ServiceStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Connected => "CONNECTED",
            Self::Disconnected => "DISCONNECTED",
            Self::Disabled => "DISABLED",
            Self::Degraded => "DEGRADED",
            Self::ConfigurationRequired => "CONFIGURATION_REQUIRED",
            Self::QuotaWarning => "QUOTA_WARNING",
            Self::Error => "ERROR",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyReport {
    pub name: String,
    pub status: ServiceStatus,
    pub latency_ms: Option<u64>,
    pub detail: Option<String>,
}
