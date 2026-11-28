use crate::errors::EscrowError;
use crate::state::AgreementAccount;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct ReleaseFunds<'info> {
    pub authority: Signer<'info>,
    #[account(mut)]
    pub agreement: Account<'info, AgreementAccount>,
}

/// Scaffold: no arbitrary withdraw path. Token release CPI disabled until tests pass.
pub fn handler(_ctx: Context<ReleaseFunds>) -> Result<()> {
    err!(EscrowError::NotEnabled)
}
