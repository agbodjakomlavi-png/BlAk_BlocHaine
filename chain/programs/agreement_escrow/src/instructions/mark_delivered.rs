use crate::constants::AGREEMENT_SEED;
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

pub fn handler(ctx: Context<MarkDelivered>, evidence_hash: [u8; 32]) -> Result<()> {
    let a = &mut ctx.accounts.agreement;
    require!(evidence_hash != [0u8; 32], EscrowError::InvalidEvidenceHash);
    require!(
        a.status == AgreementStatus::Funded,
        EscrowError::InvalidStatusTransition
    );
    a.evidence_hash = evidence_hash;
    a.status = AgreementStatus::Delivered;
    emit!(DeliveryMarked {
        agreement: a.key(),
        evidence_hash,
    });
    Ok(())
}
