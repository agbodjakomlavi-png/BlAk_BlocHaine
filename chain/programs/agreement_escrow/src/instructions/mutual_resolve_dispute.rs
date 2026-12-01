use crate::constants::AGREEMENT_SEED;
use crate::errors::EscrowError;
use crate::state::AgreementAccount;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct MutualResolveDispute<'info> {
    pub client: Signer<'info>,
    pub provider: Signer<'info>,
    #[account(
        mut,
        has_one = client @ EscrowError::Unauthorized,
        has_one = provider @ EscrowError::Unauthorized,
        seeds = [AGREEMENT_SEED, agreement.client.as_ref(), agreement.agreement_id.as_ref()],
        bump = agreement.bump
    )]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(_ctx: Context<MutualResolveDispute>, _release_to_provider_bps: u16) -> Result<()> {
    err!(EscrowError::NotEnabled)
}
