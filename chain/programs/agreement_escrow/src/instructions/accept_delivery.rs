use crate::errors::EscrowError;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AcceptDelivery<'info> {
    pub client: Signer<'info>,
    #[account(mut, has_one = client @ EscrowError::Unauthorized)]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(ctx: Context<AcceptDelivery>) -> Result<()> {
    let a = &mut ctx.accounts.agreement;
    require!(
        a.status == AgreementStatus::Delivered,
        EscrowError::InvalidStatusTransition
    );
    a.status = AgreementStatus::DeliveryAccepted;
    Ok(())
}
