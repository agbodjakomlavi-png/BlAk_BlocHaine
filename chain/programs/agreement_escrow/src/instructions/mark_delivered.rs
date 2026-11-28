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
    )]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(ctx: Context<MarkDelivered>, evidence_hash: [u8; 32]) -> Result<()> {
    let a = &mut ctx.accounts.agreement;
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
