use anchor_lang::prelude::*;

#[account]
pub struct PlatformConfig {
    pub authority: Pubkey,
    pub fee_bps: u16,
    pub bump: u8,
    pub paused: bool,
}

impl PlatformConfig {
    pub const LEN: usize = 8 + 32 + 2 + 1 + 1;
}

#[account]
pub struct AssetConfig {
    pub mint: Pubkey,
    pub decimals: u8,
    pub allowed: bool,
    pub bump: u8,
}

impl AssetConfig {
    pub const LEN: usize = 8 + 32 + 1 + 1 + 1;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum AgreementStatus {
    Proposed,
    Accepted,
    Funded,
    Delivered,
    Disputed,
    Completed,
    Refunded,
    PartiallySettled,
    Cancelled,
    Expired,
}

#[account]
pub struct AgreementAccount {
    pub agreement_id: [u8; 32],
    pub document_hash: [u8; 32],
    pub client: Pubkey,
    pub provider: Pubkey,
    pub arbitrator: Pubkey,
    pub mint: Pubkey,
    pub amount: u64,
    pub funded_amount: u64,
    pub released_amount: u64,
    pub refunded_amount: u64,
    pub evidence_hash: [u8; 32],
    pub evidence_ref: String,
    pub review_deadline: i64,
    pub status: AgreementStatus,
    pub client_accepted: bool,
    pub provider_accepted: bool,
    pub delivery_accepted: bool,
    pub bump: u8,
}

impl AgreementAccount {
    pub const LEN: usize =
        8 + 32 + 32 + 32 + 32 + 32 + 32 + 8 + 8 + 8 + 8 + 32 + 4 + 200 + 8 + 1 + 1 + 1 + 1 + 1;
}

/// PDA authority for the vault token account.
#[account]
pub struct VaultAuthority {
    pub agreement: Pubkey,
    pub bump: u8,
}

impl VaultAuthority {
    pub const LEN: usize = 8 + 32 + 1;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::MAX_EVIDENCE_REF_LEN;

    #[test]
    fn agreement_account_fits_maximum_evidence_reference() {
        let account = AgreementAccount {
            agreement_id: [1; 32],
            document_hash: [2; 32],
            client: Pubkey::new_unique(),
            provider: Pubkey::new_unique(),
            arbitrator: Pubkey::new_unique(),
            mint: Pubkey::new_unique(),
            amount: 1,
            funded_amount: 1,
            released_amount: 0,
            refunded_amount: 0,
            evidence_hash: [3; 32],
            evidence_ref: "x".repeat(MAX_EVIDENCE_REF_LEN),
            review_deadline: 1,
            status: AgreementStatus::Delivered,
            client_accepted: false,
            provider_accepted: false,
            delivery_accepted: false,
            bump: 1,
        };
        let mut serialized = Vec::new();

        account.try_serialize(&mut serialized).unwrap();

        assert_eq!(serialized.len(), AgreementAccount::LEN);
    }
}
