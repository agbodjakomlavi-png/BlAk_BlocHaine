#![allow(clippy::result_large_err)]

use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("agEscrow1111111111111111111111111111111111");

/// Agreement escrow program — foundations only.
/// Instructions are scaffolded; fund movement is NOT production-safe until
/// security checks and tests are completed.
#[program]
pub mod agreement_escrow {
    use super::*;

    pub fn initialize_config(ctx: Context<InitializeConfig>, fee_bps: u16) -> Result<()> {
        instructions::initialize_config::handler(ctx, fee_bps)
    }

    pub fn register_asset(ctx: Context<RegisterAsset>, decimals: u8) -> Result<()> {
        instructions::register_asset::handler(ctx, decimals)
    }

    pub fn initialize_agreement(
        ctx: Context<InitializeAgreement>,
        agreement_id: [u8; 32],
        amount: u64,
        content_hash: [u8; 32],
    ) -> Result<()> {
        instructions::initialize_agreement::handler(ctx, agreement_id, amount, content_hash)
    }

    pub fn accept_agreement(ctx: Context<AcceptAgreement>) -> Result<()> {
        instructions::accept_agreement::handler(ctx)
    }

    /// FUND MOVEMENT — scaffold only. Not safe for real value.
    pub fn fund_escrow(ctx: Context<FundEscrow>, amount: u64) -> Result<()> {
        instructions::fund_escrow::handler(ctx, amount)
    }

    pub fn mark_delivered(ctx: Context<MarkDelivered>, evidence_hash: [u8; 32]) -> Result<()> {
        instructions::mark_delivered::handler(ctx, evidence_hash)
    }

    pub fn accept_delivery(ctx: Context<AcceptDelivery>) -> Result<()> {
        instructions::accept_delivery::handler(ctx)
    }

    pub fn raise_dispute(ctx: Context<RaiseDispute>) -> Result<()> {
        instructions::raise_dispute::handler(ctx)
    }

    pub fn resolve_dispute(ctx: Context<ResolveDispute>, release_to_provider_bps: u16) -> Result<()> {
        instructions::resolve_dispute::handler(ctx, release_to_provider_bps)
    }

    pub fn mutual_resolve_dispute(
        ctx: Context<MutualResolveDispute>,
        release_to_provider_bps: u16,
    ) -> Result<()> {
        instructions::mutual_resolve_dispute::handler(ctx, release_to_provider_bps)
    }

    /// FUND MOVEMENT — scaffold only.
    pub fn release_funds(ctx: Context<ReleaseFunds>) -> Result<()> {
        instructions::release_funds::handler(ctx)
    }

    /// FUND MOVEMENT — scaffold only.
    pub fn refund_escrow(ctx: Context<RefundEscrow>) -> Result<()> {
        instructions::refund_escrow::handler(ctx)
    }
}
