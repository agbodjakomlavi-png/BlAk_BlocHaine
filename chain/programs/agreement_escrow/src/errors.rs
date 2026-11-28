use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Unauthorized signer")]
    Unauthorized,
    #[msg("Invalid status transition")]
    InvalidStatusTransition,
    #[msg("Asset not whitelisted")]
    AssetNotWhitelisted,
    #[msg("Mint mismatch")]
    MintMismatch,
    #[msg("Decimal mismatch")]
    DecimalMismatch,
    #[msg("Invalid amount")]
    InvalidAmount,
    #[msg("Already funded — double payment forbidden")]
    AlreadyFunded,
    #[msg("Escrow not funded")]
    NotFunded,
    #[msg("Arbitrary withdrawal is forbidden")]
    ArbitraryWithdrawForbidden,
    #[msg("Fee basis points too high")]
    FeeTooHigh,
    #[msg("Program upgrade authority check failed")]
    UpgradeAuthorityProtected,
    #[msg("Instruction not enabled — foundations only")]
    NotEnabled,
}
