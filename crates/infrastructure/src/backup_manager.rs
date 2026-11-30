//! Backup manager scaffold — never claims a backup is valid without verification.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{InfraError, ServiceStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BackupState {
    Pending,
    Running,
    Verified,
    Failed,
    Missing,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupRecord {
    pub id: Uuid,
    pub created_at: DateTime<Utc>,
    pub source: String,
    pub checksum_sha256: Option<String>,
    pub encrypted: bool,
    pub state: BackupState,
    pub notes: String,
}

#[derive(Debug, Default)]
pub struct BackupManager {
    pub history: Vec<BackupRecord>,
}

impl BackupManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn last_restorable(&self) -> Option<&BackupRecord> {
        self.history
            .iter()
            .rev()
            .find(|b| b.state == BackupState::Verified)
    }

    /// Refuse to delete the last restorable backup.
    pub fn can_delete(&self, id: Uuid) -> Result<(), InfraError> {
        if let Some(last) = self.last_restorable() {
            if last.id == id {
                return Err(InfraError::Config(
                    "refusing to delete the last restorable backup".into(),
                ));
            }
        }
        Ok(())
    }

    pub fn status(&self) -> ServiceStatus {
        match self.last_restorable() {
            Some(_) => ServiceStatus::Connected,
            None => ServiceStatus::ConfigurationRequired,
        }
    }

    /// Documented targets — actual RPO/RTO depend on ops schedule.
    pub fn documented_rpo_rto(&self) -> (&'static str, &'static str) {
        (
            "RPO target (dev): <= 24h once automated dumps are scheduled",
            "RTO target (dev): manual restore procedure; not yet timed in production",
        )
    }
}
