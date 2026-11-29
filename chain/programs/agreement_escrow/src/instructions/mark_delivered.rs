use crate::constants::{AGREEMENT_SEED, MAX_EVIDENCE_REF_LEN, REVIEW_PERIOD_SECONDS};
use crate::errors::EscrowError;
use crate::events::DeliveryMarked;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct MarkDelivered<'info> {
    pub provider: Signer<'info>,
    #[account(
        mut,
        has_one = provider @ EscrowError::Unauthorized,
        seeds = [AGREEMENT_SEED, agreement.client.as_ref(), agreement.agreement_id.as_ref()],
        bump = agreement.bump
    )]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(
    ctx: Context<MarkDelivered>,
    evidence_hash: [u8; 32],
    evidence_ref: String,
) -> Result<()> {
    let a = &mut ctx.accounts.agreement;
    require!(evidence_hash != [0u8; 32], EscrowError::InvalidEvidenceHash);
    require!(
        !evidence_ref.is_empty() && evidence_ref.len() <= MAX_EVIDENCE_REF_LEN,
        EscrowError::InvalidEvidenceRef
    );
    require!(
        a.status == AgreementStatus::Funded,
        EscrowError::InvalidStatusTransition
    );
    let review_deadline = Clock::get()?
        .unix_timestamp
        .checked_add(REVIEW_PERIOD_SECONDS)
        .ok_or(EscrowError::InvalidAmount)?;
    a.evidence_hash = evidence_hash;
    a.evidence_ref = evidence_ref.clone();
    a.review_deadline = review_deadline;
    a.status = AgreementStatus::Delivered;
    emit!(DeliveryMarked {
        agreement: a.key(),
        evidence_hash,
        evidence_ref,
        review_deadline,
    });
    Ok(())
}
