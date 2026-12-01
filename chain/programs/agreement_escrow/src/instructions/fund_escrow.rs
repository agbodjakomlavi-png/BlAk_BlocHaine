use crate::constants::{
    AGREEMENT_SEED, ASSET_SEED, CONFIG_SEED, USDC_DEVNET_MINT, VAULT_AUTH_SEED,
};
use crate::errors::EscrowError;
use crate::state::{
    AgreementAccount, AgreementStatus, AssetConfig, PlatformConfig, VaultAuthority,
};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, TransferChecked};

#[derive(Accounts)]
pub struct FundEscrow<'info> {
    #[account(mut)]
    pub client: Signer<'info>,
    #[account(
        mut,
        has_one = client @ EscrowError::Unauthorized,
        has_one = mint @ EscrowError::MintMismatch,
        seeds = [AGREEMENT_SEED, agreement.client.as_ref(), agreement.agreement_id.as_ref()],
        bump = agreement.bump
    )]
    pub agreement: Account<'info, AgreementAccount>,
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
        mut,
        constraint = client_token_account.owner == client.key() @ EscrowError::Unauthorized,
        constraint = client_token_account.mint == mint.key() @ EscrowError::MintMismatch
    )]
    pub client_token_account: Account<'info, TokenAccount>,
    #[account(
        seeds = [VAULT_AUTH_SEED, agreement.key().as_ref()],
        bump = vault_authority.bump,
        constraint = vault_authority.agreement == agreement.key() @ EscrowError::InvalidVaultOwner
    )]
    pub vault_authority: Account<'info, VaultAuthority>,
    #[account(
        mut,
        constraint = vault_token_account.owner == vault_authority.key() @ EscrowError::InvalidVaultOwner,
        constraint = vault_token_account.mint == mint.key() @ EscrowError::InvalidVaultMint
    )]
    pub vault_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<FundEscrow>, amount: u64) -> Result<()> {
    let agreement = &ctx.accounts.agreement;
    require!(!ctx.accounts.config.paused, EscrowError::PlatformPaused);
    require!(amount > 0, EscrowError::InvalidAmount);
    require_keys_eq!(
        ctx.accounts.mint.key(),
        USDC_DEVNET_MINT,
        EscrowError::UnsupportedMint
    );
    require!(
        agreement.status == AgreementStatus::Accepted,
        EscrowError::InvalidStatusTransition
    );
    require!(
        agreement.client_accepted && agreement.provider_accepted,
        EscrowError::PartiesNotAccepted
    );
    require!(
        ctx.accounts.mint.decimals == ctx.accounts.asset_config.decimals,
        EscrowError::DecimalMismatch
    );
    require!(
        ctx.accounts.mint.to_account_info().owner == &ctx.accounts.token_program.key(),
        EscrowError::Token2022Forbidden
    );
    require!(agreement.funded_amount == 0, EscrowError::AlreadyFunded);
    require!(amount == agreement.amount, EscrowError::InvalidAmount);
    require_keys_eq!(
        ctx.accounts.vault_token_account.key(),
        anchor_spl::associated_token::get_associated_token_address(
            &ctx.accounts.vault_authority.key(),
            &ctx.accounts.mint.key()
        ),
        EscrowError::InvalidVaultOwner
    );
    require!(
        ctx.accounts.client_token_account.amount >= amount,
        EscrowError::InsufficientVaultBalance
    );

    let transfer = TransferChecked {
        from: ctx.accounts.client_token_account.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.vault_token_account.to_account_info(),
        authority: ctx.accounts.client.to_account_info(),
    };
    let cpi = CpiContext::new(ctx.accounts.token_program.to_account_info(), transfer);
    token::transfer_checked(cpi, amount, ctx.accounts.mint.decimals)?;

    let agreement = &mut ctx.accounts.agreement;
    agreement.funded_amount = agreement
        .funded_amount
        .checked_add(amount)
        .ok_or(EscrowError::InvalidAmount)?;
    require!(
        agreement.funded_amount == agreement.amount,
        EscrowError::InvalidAmount
    );
    agreement.status = AgreementStatus::Funded;
    emit!(crate::events::EscrowFunded {
        agreement: agreement.key(),
        amount,
    });
    Ok(())
}
