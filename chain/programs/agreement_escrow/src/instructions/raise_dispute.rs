use crate::errors::EscrowError;
use crate::events::DisputeRaised;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct RaiseDispute<'info> {
    pub participant: Signer<'info>,
    #[account(mut)]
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
            AgreementStatus::Funded
                | AgreementStatus::Delivered
                | AgreementStatus::DeliveryAccepted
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
