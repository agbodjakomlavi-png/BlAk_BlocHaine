use crate::constants::AGREEMENT_SEED;
use crate::errors::EscrowError;
use crate::state::AgreementAccount;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct ResolveDispute<'info> {
    pub arbitrator: Signer<'info>,
    #[account(
        mut,
        has_one = arbitrator @ EscrowError::Unauthorized,
        seeds = [AGREEMENT_SEED, agreement.client.as_ref(), agreement.agreement_id.as_ref()],
        bump = agreement.bump
    )]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(_ctx: Context<ResolveDispute>, _release_to_provider_bps: u16) -> Result<()> {
    err!(EscrowError::NotEnabled)
}
