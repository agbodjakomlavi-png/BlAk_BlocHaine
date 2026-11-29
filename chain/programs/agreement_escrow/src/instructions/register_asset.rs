use crate::constants::{ASSET_SEED, CONFIG_SEED};
use crate::errors::EscrowError;
use crate::events::AssetRegistered;
use crate::state::{AssetConfig, PlatformConfig};
use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token};

#[derive(Accounts)]
pub struct RegisterAsset<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ EscrowError::Unauthorized
    )]
    pub config: Account<'info, PlatformConfig>,
    pub mint: Account<'info, Mint>,
    #[account(
        init,
        payer = authority,
        space = AssetConfig::LEN,
        seeds = [ASSET_SEED, mint.key().as_ref()],
        bump
    )]
    pub asset_config: Account<'info, AssetConfig>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<RegisterAsset>, decimals: u8) -> Result<()> {
    require!(
        ctx.accounts.mint.to_account_info().owner == &ctx.accounts.token_program.key(),
        EscrowError::Token2022Forbidden
    );
    require!(
        ctx.accounts.mint.decimals == decimals,
        EscrowError::DecimalMismatch
    );
    let asset = &mut ctx.accounts.asset_config;
    asset.mint = ctx.accounts.mint.key();
    asset.decimals = decimals;
    asset.allowed = true;
    asset.bump = ctx.bumps.asset_config;
    emit!(AssetRegistered {
        mint: asset.mint,
        decimals,
    });
    Ok(())
}
