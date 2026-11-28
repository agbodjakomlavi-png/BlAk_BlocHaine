use crate::errors::EscrowError;
use crate::events::AgreementAccepted;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AcceptAgreement<'info> {
    pub participant: Signer<'info>,
    #[account(mut)]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(ctx: Context<AcceptAgreement>) -> Result<()> {
    let a = &mut ctx.accounts.agreement;
    let key = ctx.accounts.participant.key();
    if key == a.client {
        a.client_accepted = true;
    } else if key == a.provider {
        a.provider_accepted = true;
    } else {
        return err!(EscrowError::Unauthorized);
    }
    if a.client_accepted && a.provider_accepted {
        require!(
            a.status == AgreementStatus::Initialized,
            EscrowError::InvalidStatusTransition
        );
        a.status = AgreementStatus::Accepted;
    }
    emit!(AgreementAccepted {
        agreement: a.key(),
        participant: key,
    });
    Ok(())
}
