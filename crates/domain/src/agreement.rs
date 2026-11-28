use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{CurrencyCode, DomainError, DomainResult, Money};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgreementStatus {
    Draft,
    Structured,
    PendingAcceptance,
    Accepted,
    Funded,
    Delivered,
    DeliveryApproved,
    Disputed,
    Resolved,
    Released,
    Refunded,
    Cancelled,
}

impl AgreementStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Structured => "structured",
            Self::PendingAcceptance => "pending_acceptance",
            Self::Accepted => "accepted",
            Self::Funded => "funded",
            Self::Delivered => "delivered",
            Self::DeliveryApproved => "delivery_approved",
            Self::Disputed => "disputed",
            Self::Resolved => "resolved",
            Self::Released => "released",
            Self::Refunded => "refunded",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        use AgreementStatus::*;
        matches!(
            (self, next),
            (Draft, Structured)
                | (Draft, Cancelled)
                | (Structured, PendingAcceptance)
                | (Structured, Draft)
                | (PendingAcceptance, Accepted)
                | (PendingAcceptance, Cancelled)
                | (Accepted, Funded)
                | (Accepted, Cancelled)
                | (Funded, Delivered)
                | (Funded, Disputed)
                | (Funded, Refunded)
                | (Delivered, DeliveryApproved)
                | (Delivered, Disputed)
                | (DeliveryApproved, Released)
                | (DeliveryApproved, Disputed)
                | (Disputed, Resolved)
                | (Resolved, Released)
                | (Resolved, Refunded)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticipantRole {
    Client,
    Provider,
    Arbitrator,
    Observer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgreementParticipant {
    pub user_id: Uuid,
    pub role: ParticipantRole,
    pub wallet_pubkey: Option<String>,
    pub accepted_at: Option<DateTime<Utc>>,
    pub accepted_version: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agreement {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: AgreementStatus,
    pub version: u32,
    pub participants: Vec<AgreementParticipant>,
    /// Reference currency for the commercial amount (fiat ISO code).
    pub reference_currency: CurrencyCode,
    pub amount: Money,
    /// Settlement asset mint (on-chain) — distinct from reference currency.
    pub settlement_mint: Option<String>,
    pub terms_json: serde_json::Value,
    pub content_hash: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub model_version: u32,
}

impl Agreement {
    pub fn validate(&self) -> DomainResult<()> {
        if self.title.trim().is_empty() {
            return Err(DomainError::Validation("title required".into()));
        }
        if self.participants.is_empty() {
            return Err(DomainError::Validation(
                "at least one participant required".into(),
            ));
        }
        if self.amount.currency != self.reference_currency {
            return Err(DomainError::CurrencyMismatch {
                expected: self.reference_currency.as_str().to_string(),
                got: self.amount.currency.as_str().to_string(),
            });
        }
        if self.version == 0 {
            return Err(DomainError::Validation("version must be >= 1".into()));
        }
        Ok(())
    }

    pub fn transition(&mut self, next: AgreementStatus) -> DomainResult<()> {
        if !self.status.can_transition_to(next) {
            return Err(DomainError::InvalidTransition {
                from: self.status.as_str().into(),
                to: next.as_str().into(),
            });
        }
        self.status = next;
        self.updated_at = Utc::now();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CurrencyCode, Money};
    use chrono::Utc;
    use uuid::Uuid;

    fn sample() -> Agreement {
        let c = CurrencyCode::new("USD").unwrap();
        Agreement {
            id: Uuid::nil(),
            title: "Test".into(),
            description: "Desc".into(),
            status: AgreementStatus::Draft,
            version: 1,
            participants: vec![AgreementParticipant {
                user_id: Uuid::nil(),
                role: ParticipantRole::Client,
                wallet_pubkey: None,
                accepted_at: None,
                accepted_version: None,
            }],
            reference_currency: c.clone(),
            amount: Money::new(1000, c, 2).unwrap(),
            settlement_mint: None,
            terms_json: serde_json::json!({"deliverable": "report"}),
            content_hash: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            model_version: 1,
        }
    }

    #[test]
    fn valid_transition() {
        let mut a = sample();
        a.transition(AgreementStatus::Structured).unwrap();
        assert_eq!(a.status, AgreementStatus::Structured);
    }

    #[test]
    fn invalid_transition_rejected() {
        let mut a = sample();
        assert!(a.transition(AgreementStatus::Released).is_err());
    }
}
