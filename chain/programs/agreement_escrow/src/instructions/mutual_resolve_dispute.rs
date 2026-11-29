use crate::errors::EscrowError;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct MutualResolveDispute<'info> {
    pub client: Signer<'info>,
    pub provider: Signer<'info>,
    #[account(
        mut,
        has_one = client @ EscrowError::Unauthorized,
        has_one = provider @ EscrowError::Unauthorized
    )]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(ctx: Context<MutualResolveDispute>, release_to_provider_bps: u16) -> Result<()> {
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
    let _ = release_to_provider_bps;
    Ok(())
}
