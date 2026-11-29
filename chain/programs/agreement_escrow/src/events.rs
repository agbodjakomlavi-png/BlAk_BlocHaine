use anchor_lang::prelude::*;

#[event]
pub struct ConfigInitialized {
    pub authority: Pubkey,
    pub fee_bps: u16,
}

#[event]
pub struct AssetRegistered {
    pub mint: Pubkey,
    pub decimals: u8,
}

#[event]
pub struct AgreementInitialized {
    pub agreement_id: [u8; 32],
    pub document_hash: [u8; 32],
    pub client: Pubkey,
    pub provider: Pubkey,
    pub amount: u64,
}

#[event]
pub struct AgreementAccepted {
    pub agreement: Pubkey,
    pub participant: Pubkey,
}

#[event]
pub struct EscrowFunded {
    pub agreement: Pubkey,
    pub amount: u64,
}

#[event]
pub struct DeliveryMarked {
    pub agreement: Pubkey,
    pub evidence_hash: [u8; 32],
    pub evidence_ref: String,
    pub review_deadline: i64,
}

#[event]
pub struct DeliveryAccepted {
    pub agreement: Pubkey,
    pub client: Pubkey,
}

#[event]
pub struct FundsReleased {
    pub agreement: Pubkey,
    pub provider: Pubkey,
    pub amount: u64,
}

#[event]
pub struct DisputeRaised {
    pub agreement: Pubkey,
    pub by: Pubkey,
}

#[event]
pub struct DisputeResolved {
    pub agreement: Pubkey,
    pub release_to_provider_bps: u16,
}
