use crate::constants::AGREEMENT_SEED;
use crate::errors::EscrowError;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AcceptDelivery<'info> {
    pub client: Signer<'info>,
    #[account(
        mut,
        has_one = client @ EscrowError::Unauthorized,
        seeds = [AGREEMENT_SEED, agreement.client.as_ref(), agreement.agreement_id.as_ref()],
        bump = agreement.bump
    )]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(ctx: Context<AcceptDelivery>) -> Result<()> {
    let a = &mut ctx.accounts.agreement;
    require!(
        a.status == AgreementStatus::Delivered,
        EscrowError::InvalidStatusTransition
    );
    require!(
        a.evidence_hash != [0u8; 32],
        EscrowError::InvalidEvidenceHash
    );
    require!(!a.delivery_accepted, EscrowError::InvalidStatusTransition);
    a.delivery_accepted = true;
    emit!(crate::events::DeliveryAccepted {
        agreement: a.key(),
        client: ctx.accounts.client.key(),
    });
    Ok(())
}
