use crate::errors::EscrowError;
use crate::events::DisputeResolved;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct ResolveDispute<'info> {
    pub arbitrator: Signer<'info>,
    #[account(mut, has_one = arbitrator @ EscrowError::Unauthorized)]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(ctx: Context<ResolveDispute>, release_to_provider_bps: u16) -> Result<()> {
    require!(
        release_to_provider_bps <= 10_000,
        EscrowError::InvalidAmount
    );
    let a = &mut ctx.accounts.agreement;
    require!(
        a.status == AgreementStatus::Disputed,
        EscrowError::InvalidStatusTransition
    );
    a.status = AgreementStatus::PartiallySettled;
    emit!(DisputeResolved {
        agreement: a.key(),
        release_to_provider_bps,
    });
    Ok(())
}
