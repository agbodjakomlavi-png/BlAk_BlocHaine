use crate::errors::EscrowError;
use crate::state::AgreementAccount;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct RefundEscrow<'info> {
    pub authority: Signer<'info>,
    #[account(mut)]
    pub agreement: Account<'info, AgreementAccount>,
}

/// Scaffold: refund CPI disabled — no arbitrary withdrawal.
pub fn handler(_ctx: Context<RefundEscrow>) -> Result<()> {
    err!(EscrowError::NotEnabled)
}
