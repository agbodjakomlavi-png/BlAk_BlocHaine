use chrono::Utc;
use domain::{
    Agreement, AgreementParticipant, AgreementStatus, CurrencyCode, DomainError, Money,
    ParticipantRole,
};
use integrity_engine::{calculate_sha256, canonicalize_json};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error(transparent)]
    Integrity(#[from] integrity_engine::IntegrityError),
}

pub struct AgreementService;

impl AgreementService {
    pub fn create_agreement(
        title: String,
        description: String,
        reference_currency: CurrencyCode,
        amount_minor: i64,
        scale: u8,
        client_id: Uuid,
    ) -> Result<Agreement, AppError> {
        let amount = Money::new(amount_minor, reference_currency.clone(), scale)?;
        let now = Utc::now();
        let agreement = Agreement {
            id: Uuid::new_v4(),
            title,
            description,
            status: AgreementStatus::Draft,
            version: 1,
            participants: vec![AgreementParticipant {
                user_id: client_id,
                role: ParticipantRole::Client,
                wallet_pubkey: None,
                accepted_at: None,
                accepted_version: None,
            }],
            reference_currency,
            amount,
            settlement_mint: None,
            terms_json: serde_json::json!({}),
            content_hash: None,
            created_at: now,
            updated_at: now,
            model_version: domain::DOMAIN_MODEL_VERSION,
        };
        agreement.validate()?;
        Ok(agreement)
    }

    pub fn structure_agreement(
        agreement: &mut Agreement,
        terms: serde_json::Value,
    ) -> Result<(), AppError> {
        agreement.terms_json = terms;
        let canonical = canonicalize_json(&agreement.terms_json)?;
        agreement.content_hash = Some(calculate_sha256(canonical.as_bytes()));
        agreement.transition(AgreementStatus::Structured)?;
        agreement.validate()?;
        Ok(())
    }

    pub fn validate_agreement(agreement: &Agreement) -> Result<(), AppError> {
        agreement.validate()?;
        Ok(())
    }

    pub fn accept_agreement(
        agreement: &mut Agreement,
        user_id: Uuid,
        expected_version: u32,
    ) -> Result<(), AppError> {
        if agreement.version != expected_version {
            return Err(AppError::Domain(DomainError::VersionConflict {
                expected: expected_version,
                got: agreement.version,
            }));
        }
        let participant = agreement
            .participants
            .iter_mut()
            .find(|p| p.user_id == user_id)
            .ok_or_else(|| DomainError::NotFound("participant".into()))?;
        participant.accepted_at = Some(Utc::now());
        participant.accepted_version = Some(agreement.version);
        if agreement.status == AgreementStatus::PendingAcceptance
            || agreement.status == AgreementStatus::Structured
        {
            if agreement.status == AgreementStatus::Structured {
                agreement.transition(AgreementStatus::PendingAcceptance)?;
            }
            agreement.transition(AgreementStatus::Accepted)?;
        } else {
            return Err(AppError::Domain(DomainError::InvalidTransition {
                from: agreement.status.as_str().into(),
                to: "accepted".into(),
            }));
        }
        Ok(())
    }

    /// Material term changes create a new version and require re-acceptance.
    pub fn version_agreement(
        agreement: &mut Agreement,
        new_terms: serde_json::Value,
    ) -> Result<(), AppError> {
        agreement.version = agreement
            .version
            .checked_add(1)
            .ok_or(DomainError::AmountOverflow)?;
        agreement.terms_json = new_terms;
        let canonical = canonicalize_json(&agreement.terms_json)?;
        agreement.content_hash = Some(calculate_sha256(canonical.as_bytes()));
        for p in &mut agreement.participants {
            p.accepted_at = None;
            p.accepted_version = None;
        }
        agreement.status = AgreementStatus::PendingAcceptance;
        agreement.updated_at = Utc::now();
        Ok(())
    }

    pub fn get_agreement_hash(agreement: &Agreement) -> Result<Option<String>, AppError> {
        Ok(agreement.content_hash.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_and_structure() {
        let c = CurrencyCode::new("USD").unwrap();
        let mut a =
            AgreementService::create_agreement("T".into(), "D".into(), c, 100, 2, Uuid::nil())
                .unwrap();
        AgreementService::structure_agreement(&mut a, serde_json::json!({"x": 1})).unwrap();
        assert!(a.content_hash.is_some());
        assert_eq!(a.status, AgreementStatus::Structured);
    }
}
