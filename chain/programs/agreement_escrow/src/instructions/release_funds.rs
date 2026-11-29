use crate::constants::{AGREEMENT_SEED, ASSET_SEED, USDC_DEVNET_MINT, VAULT_AUTH_SEED};
use crate::errors::EscrowError;
use crate::state::{AgreementAccount, AgreementStatus, AssetConfig, VaultAuthority};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, TransferChecked};

#[derive(Accounts)]
pub struct ReleaseFunds<'info> {
    /// CHECK: account identity is constrained by `has_one`; prior acceptance is stored on the agreement
    pub client: UncheckedAccount<'info>,
    #[account(
        mut,
        has_one = client @ EscrowError::Unauthorized,
        has_one = provider @ EscrowError::InvalidDestination,
        has_one = mint @ EscrowError::MintMismatch,
        seeds = [AGREEMENT_SEED, agreement.client.as_ref(), agreement.agreement_id.as_ref()],
        bump = agreement.bump
    )]
    pub agreement: Account<'info, AgreementAccount>,
    /// CHECK: provider key is verified by has_one on agreement
    pub provider: UncheckedAccount<'info>,
    pub mint: Account<'info, Mint>,
    #[account(
        seeds = [ASSET_SEED, mint.key().as_ref()],
        bump = asset_config.bump,
        constraint = asset_config.allowed @ EscrowError::AssetNotWhitelisted,
        constraint = asset_config.mint == mint.key() @ EscrowError::MintMismatch,
        constraint = asset_config.decimals == mint.decimals @ EscrowError::DecimalMismatch
    )]
    pub asset_config: Account<'info, AssetConfig>,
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
    #[account(
        mut,
        constraint = provider_token_account.owner == provider.key() @ EscrowError::InvalidDestination,
        constraint = provider_token_account.mint == mint.key() @ EscrowError::MintMismatch
    )]
    pub provider_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<ReleaseFunds>) -> Result<()> {
    let agreement = &ctx.accounts.agreement;
    require_keys_eq!(
        ctx.accounts.mint.key(),
        USDC_DEVNET_MINT,
        EscrowError::UnsupportedMint
    );
    require!(
        agreement.status == AgreementStatus::Delivered,
        EscrowError::InvalidStatusTransition
    );
    let review_period_ended = Clock::get()?.unix_timestamp >= agreement.review_deadline;
    require!(
        agreement.delivery_accepted || review_period_ended,
        EscrowError::ReviewPeriodActive
    );
    require!(agreement.released_amount == 0, EscrowError::AlreadyReleased);
    require!(
        agreement.funded_amount == agreement.amount,
        EscrowError::FundedAmountMismatch
    );
    require!(
        ctx.accounts.vault_token_account.amount >= agreement.amount,
        EscrowError::InsufficientVaultBalance
    );
    require_keys_eq!(
        ctx.accounts.vault_token_account.key(),
        anchor_spl::associated_token::get_associated_token_address(
            &ctx.accounts.vault_authority.key(),
            &ctx.accounts.mint.key()
        ),
        EscrowError::InvalidVaultOwner
    );
    require!(
        ctx.accounts.mint.decimals == ctx.accounts.asset_config.decimals,
        EscrowError::DecimalMismatch
    );
    require!(
        ctx.accounts.mint.to_account_info().owner == &ctx.accounts.token_program.key(),
        EscrowError::Token2022Forbidden
    );

    let amount = agreement.amount;
    let agreement_key = ctx.accounts.agreement.key();
    let bump = ctx.accounts.vault_authority.bump;
    let seeds = [VAULT_AUTH_SEED, agreement_key.as_ref(), &[bump]];
    let signer_seeds = [&seeds[..]];
    let transfer = TransferChecked {
        from: ctx.accounts.vault_token_account.to_account_info(),
        mint: ctx.accounts.mint.to_account_info(),
        to: ctx.accounts.provider_token_account.to_account_info(),
        authority: ctx.accounts.vault_authority.to_account_info(),
    };
    let cpi = CpiContext::new_with_signer(
        ctx.accounts.token_program.to_account_info(),
        transfer,
        &signer_seeds,
    );
    token::transfer_checked(cpi, amount, ctx.accounts.mint.decimals)?;

    let agreement = &mut ctx.accounts.agreement;
    agreement.released_amount = amount;
    agreement.status = AgreementStatus::Completed;
    emit!(crate::events::FundsReleased {
        agreement: agreement.key(),
        provider: ctx.accounts.provider.key(),
        amount,
    });
    Ok(())
}
