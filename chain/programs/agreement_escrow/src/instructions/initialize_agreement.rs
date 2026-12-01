use crate::constants::{
    AGREEMENT_SEED, ASSET_SEED, CONFIG_SEED, USDC_DEVNET_MINT, VAULT_AUTH_SEED,
};
use crate::errors::EscrowError;
use crate::events::AgreementInitialized;
use crate::state::VaultAuthority;
use crate::state::{AgreementAccount, AgreementStatus, AssetConfig, PlatformConfig};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{Mint, Token, TokenAccount},
};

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
    #[account(
        init,
        payer = client,
        space = VaultAuthority::LEN,
        seeds = [VAULT_AUTH_SEED, agreement.key().as_ref()],
        bump
    )]
    pub vault_authority: Account<'info, VaultAuthority>,
    #[account(
        init,
        payer = client,
        associated_token::mint = mint,
        associated_token::authority = vault_authority
    )]
    pub vault_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitializeAgreement>,
    agreement_id: [u8; 32],
    amount: u64,
    document_hash: [u8; 32],
) -> Result<()> {
    require!(amount > 0, EscrowError::InvalidAmount);
    require_keys_eq!(
        ctx.accounts.mint.key(),
        USDC_DEVNET_MINT,
        EscrowError::UnsupportedMint
    );
    require!(document_hash != [0u8; 32], EscrowError::InvalidDocumentHash);
    require!(
        ctx.accounts.mint.decimals == ctx.accounts.asset_config.decimals,
        EscrowError::DecimalMismatch
    );
    require!(
        ctx.accounts.mint.to_account_info().owner == &ctx.accounts.token_program.key(),
        EscrowError::Token2022Forbidden
    );
    let agreement_key = ctx.accounts.agreement.key();
    let client = ctx.accounts.client.key();
    let provider = ctx.accounts.provider.key();
    let a = &mut ctx.accounts.agreement;
    a.agreement_id = agreement_id;
    a.document_hash = document_hash;
    a.client = ctx.accounts.client.key();
    a.provider = ctx.accounts.provider.key();
    a.arbitrator = ctx.accounts.arbitrator.key();
    a.mint = ctx.accounts.mint.key();
    a.amount = amount;
    a.funded_amount = 0;
    a.evidence_hash = [0u8; 32];
    a.evidence_ref = String::new();
    a.review_deadline = 0;
    a.released_amount = 0;
    a.refunded_amount = 0;
    a.status = AgreementStatus::Proposed;
    a.client_accepted = false;
    a.provider_accepted = false;
    a.delivery_accepted = false;
    a.bump = ctx.bumps.agreement;
    ctx.accounts.vault_authority.agreement = agreement_key;
    ctx.accounts.vault_authority.bump = ctx.bumps.vault_authority;
    emit!(AgreementInitialized {
        agreement_id,
        document_hash,
        client,
        provider,
        amount,
    });
    Ok(())
}
