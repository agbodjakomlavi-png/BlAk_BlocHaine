use crate::constants::AGREEMENT_SEED;
use crate::errors::EscrowError;
use crate::events::DisputeRaised;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct RaiseDispute<'info> {
    pub participant: Signer<'info>,
    #[account(
        mut,
        seeds = [AGREEMENT_SEED, agreement.client.as_ref(), agreement.agreement_id.as_ref()],
        bump = agreement.bump
    )]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(ctx: Context<RaiseDispute>) -> Result<()> {
    let a = &mut ctx.accounts.agreement;
    let key = ctx.accounts.participant.key();
    require!(
        key == a.client || key == a.provider,
        EscrowError::Unauthorized
    );
    require!(
        matches!(
            a.status,
            AgreementStatus::Funded | AgreementStatus::Delivered
        ),
        EscrowError::InvalidStatusTransition
    );
    a.status = AgreementStatus::Disputed;
    emit!(DisputeRaised {
        agreement: a.key(),
        by: key,
    });
    Ok(())
}
