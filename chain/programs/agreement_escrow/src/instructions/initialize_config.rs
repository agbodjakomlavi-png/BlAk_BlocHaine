use crate::constants::{CONFIG_SEED, MAX_FEE_BPS};
use crate::errors::EscrowError;
use crate::events::ConfigInitialized;
use crate::state::PlatformConfig;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = PlatformConfig::LEN,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub config: Account<'info, PlatformConfig>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeConfig>, fee_bps: u16) -> Result<()> {
    require!(fee_bps <= MAX_FEE_BPS, EscrowError::FeeTooHigh);
    let config = &mut ctx.accounts.config;
    config.authority = ctx.accounts.authority.key();
    config.fee_bps = fee_bps;
    config.bump = ctx.bumps.config;
    config.paused = false;
    emit!(ConfigInitialized {
        authority: config.authority,
        fee_bps,
    });
    Ok(())
}
