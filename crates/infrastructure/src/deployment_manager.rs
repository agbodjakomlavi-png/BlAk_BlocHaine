//! Deployment abstraction — no paid host auto-selection.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DeploymentMode {
    SingleInstance,
    Rolling,
    BlueGreen,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentManager {
    pub active_version: String,
    pub previous_version: Option<String>,
    pub mode: DeploymentMode,
    pub zero_downtime_claimed: bool,
}

impl DeploymentManager {
    pub fn single_instance(active_version: impl Into<String>) -> Self {
        Self {
            active_version: active_version.into(),
            previous_version: None,
            mode: DeploymentMode::SingleInstance,
            // Honest: single instance cannot claim zero downtime.
            zero_downtime_claimed: false,
        }
    }

    pub fn promote(&mut self, new_version: String) {
        self.previous_version = Some(self.active_version.clone());
        self.active_version = new_version;
    }

    pub fn can_enable_rolling(&self, instance_count: u32) -> bool {
        instance_count >= 2
    }
}
