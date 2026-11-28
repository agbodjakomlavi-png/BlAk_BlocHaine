use crate::constants::{AGREEMENT_SEED, ASSET_SEED, CONFIG_SEED};
use crate::errors::EscrowError;
use crate::events::AgreementInitialized;
use crate::state::{AgreementAccount, AgreementStatus, AssetConfig, PlatformConfig};
use anchor_lang::prelude::*;
use anchor_spl::token::Mint;

#[derive(Accounts)]
#[instruction(agreement_id: [u8; 32])]
pub struct InitializeAgreement<'info> {
    #[account(mut)]
    pub client: Signer<'info>,
    /// CHECK: provider pubkey stored on account; acceptance verified later
    pub provider: UncheckedAccount<'info>,
    /// CHECK: arbitrator policy — must be platform-configured in later phases
    pub arbitrator: UncheckedAccount<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, PlatformConfig>,
    pub mint: Account<'info, Mint>,
    #[account(
        seeds = [ASSET_SEED, mint.key().as_ref()],
        bump = asset_config.bump,
        constraint = asset_config.allowed @ EscrowError::AssetNotWhitelisted,
        constraint = asset_config.mint == mint.key() @ EscrowError::MintMismatch
    )]
    pub asset_config: Account<'info, AssetConfig>,
    #[account(
        init,
        payer = client,
        space = AgreementAccount::LEN,
        seeds = [AGREEMENT_SEED, client.key().as_ref(), agreement_id.as_ref()],
        bump
    )]
    pub agreement: Account<'info, AgreementAccount>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitializeAgreement>,
    agreement_id: [u8; 32],
    amount: u64,
    content_hash: [u8; 32],
) -> Result<()> {
    require!(amount > 0, EscrowError::InvalidAmount);
    require!(
        ctx.accounts.mint.decimals == ctx.accounts.asset_config.decimals,
        EscrowError::DecimalMismatch
    );
    let a = &mut ctx.accounts.agreement;
    a.agreement_id = agreement_id;
    a.client = ctx.accounts.client.key();
    a.provider = ctx.accounts.provider.key();
    a.arbitrator = ctx.accounts.arbitrator.key();
    a.mint = ctx.accounts.mint.key();
    a.amount = amount;
    a.funded_amount = 0;
    a.content_hash = content_hash;
    a.evidence_hash = [0u8; 32];
    a.status = AgreementStatus::Initialized;
    a.client_accepted = false;
    a.provider_accepted = false;
    a.bump = ctx.bumps.agreement;
    emit!(AgreementInitialized {
        agreement_id,
        client: a.client,
        provider: a.provider,
        amount,
    });
    Ok(())
}
