use crate::constants::AGREEMENT_SEED;
use crate::errors::EscrowError;
use crate::events::AgreementAccepted;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AcceptAgreement<'info> {
    pub participant: Signer<'info>,
    #[account(
        mut,
        seeds = [AGREEMENT_SEED, agreement.client.as_ref(), agreement.agreement_id.as_ref()],
        bump = agreement.bump
    )]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(ctx: Context<AcceptAgreement>) -> Result<()> {
    let a = &mut ctx.accounts.agreement;
    let key = ctx.accounts.participant.key();
    if key == a.client {
        require!(!a.client_accepted, EscrowError::AlreadyAccepted);
        a.client_accepted = true;
    } else if key == a.provider {
        require!(!a.provider_accepted, EscrowError::AlreadyAccepted);
        a.provider_accepted = true;
    } else {
        return err!(EscrowError::Unauthorized);
    }
    if a.client_accepted && a.provider_accepted {
        require!(
            a.status == AgreementStatus::Proposed,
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
