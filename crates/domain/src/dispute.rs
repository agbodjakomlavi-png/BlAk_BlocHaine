use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{DomainError, DomainResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisputeStatus {
    Open,
    UnderReview,
    Resolved,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArbitrationOutcome {
    ReleaseToProvider,
    RefundToClient,
    Split,
    MutualAgreement,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArbitrationDecision {
    pub outcome: ArbitrationOutcome,
    /// Basis points released to provider (0..=10_000) when outcome is Split.
    pub provider_bps: Option<u16>,
    pub rationale: String,
    pub decided_by: Uuid,
    pub decided_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dispute {
    pub id: Uuid,
    pub agreement_id: Uuid,
    pub raised_by: Uuid,
    pub reason: String,
    pub status: DisputeStatus,
    pub decision: Option<ArbitrationDecision>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Dispute {
    pub fn validate(&self) -> DomainResult<()> {
        if self.reason.trim().is_empty() {
            return Err(DomainError::Validation("dispute reason required".into()));
        }
        if let Some(d) = &self.decision {
            if d.outcome == ArbitrationOutcome::Split {
                match d.provider_bps {
                    Some(bps) if bps <= 10_000 => {}
                    _ => {
                        return Err(DomainError::Validation(
                            "provider_bps required in 0..=10000 for split".into(),
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}
