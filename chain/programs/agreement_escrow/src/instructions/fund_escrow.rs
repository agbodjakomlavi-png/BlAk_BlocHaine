use crate::errors::EscrowError;
use crate::state::AgreementAccount;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct FundEscrow<'info> {
    pub payer: Signer<'info>,
    #[account(mut)]
    pub agreement: Account<'info, AgreementAccount>,
}

/// Scaffold: token CPI transfer intentionally not enabled until vault ATA + checks are complete.
pub fn handler(_ctx: Context<FundEscrow>, _amount: u64) -> Result<()> {
    err!(EscrowError::NotEnabled)
}
