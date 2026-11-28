//! Update Manager — tracks version transitions. Does not auto-deploy paid hosts.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum UpdateState {
    Pending,
    Validating,
    BackingUp,
    Migrating,
    Deploying,
    HealthCheck,
    Completed,
    Failed,
    RollbackRequired,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateRecord {
    pub id: Uuid,
    pub previous_version: String,
    pub new_version: String,
    pub created_at: DateTime<Utc>,
    pub owner: String,
    pub state: UpdateState,
    pub migrations: Vec<String>,
    pub errors: Vec<String>,
    pub recovery_notes: String,
}

#[derive(Debug, Clone)]
pub struct UpdateManager {
    pub enabled: bool,
    pub current_version: String,
    pub deployment_env: String,
    pub active: Option<UpdateRecord>,
}

impl UpdateManager {
    pub fn from_env(enabled: bool, version: String, deployment_env: String) -> Self {
        Self {
            enabled,
            current_version: version,
            deployment_env,
            active: None,
        }
    }

    pub fn begin(
        &mut self,
        new_version: String,
        owner: String,
        migrations: Vec<String>,
    ) -> UpdateRecord {
        let record = UpdateRecord {
            id: Uuid::new_v4(),
            previous_version: self.current_version.clone(),
            new_version,
            created_at: Utc::now(),
            owner,
            state: UpdateState::Pending,
            migrations,
            errors: vec![],
            recovery_notes: "Application rollback ≠ SQL rollback ≠ Solana tx cancel".into(),
        };
        self.active = Some(record.clone());
        record
    }

    pub fn mark(&mut self, state: UpdateState, error: Option<String>) {
        if let Some(active) = self.active.as_mut() {
            active.state = state;
            if let Some(e) = error {
                active.errors.push(e);
            }
            if state == UpdateState::Completed {
                self.current_version = active.new_version.clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completes_update() {
        let mut mgr = UpdateManager::from_env(true, "0.1.0".into(), "development".into());
        let _ = mgr.begin("0.1.1".into(), "delson".into(), vec!["014_expand".into()]);
        mgr.mark(UpdateState::Validating, None);
        mgr.mark(UpdateState::Completed, None);
        assert_eq!(mgr.current_version, "0.1.1");
    }
}
