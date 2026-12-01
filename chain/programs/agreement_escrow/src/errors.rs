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
    #[msg("The agreement has not been accepted by both parties")]
    PartiesNotAccepted,
    #[msg("The document hash is invalid")]
    InvalidDocumentHash,
    #[msg("The evidence hash is invalid")]
    InvalidEvidenceHash,
    #[msg("The vault token account does not belong to the expected PDA")]
    InvalidVaultOwner,
    #[msg("The vault mint does not match the agreement mint")]
    InvalidVaultMint,
    #[msg("The destination account owner is invalid")]
    InvalidDestination,
    #[msg("The vault balance is insufficient")]
    InsufficientVaultBalance,
    #[msg("The agreement has already been released")]
    AlreadyReleased,
    #[msg("Only SPL Token classic is allowed")]
    Token2022Forbidden,
    #[msg("Funded amount mismatch")]
    FundedAmountMismatch,
    #[msg("Already accepted by this party")]
    AlreadyAccepted,
    #[msg("Platform is paused")]
    PlatformPaused,
    #[msg("Only the Devnet USDC mint is supported")]
    UnsupportedMint,
    #[msg("Evidence reference is empty or too long")]
    InvalidEvidenceRef,
    #[msg("The delivery review period is still active")]
    ReviewPeriodActive,
}
