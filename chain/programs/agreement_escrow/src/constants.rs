pub const CONFIG_SEED: &[u8] = b"config";
pub const ASSET_SEED: &[u8] = b"asset";
pub const AGREEMENT_SEED: &[u8] = b"agreement";
pub const VAULT_AUTH_SEED: &[u8] = b"vault_authority";
pub const MAX_FEE_BPS: u16 = 1_000; // 10%
pub const MAX_EVIDENCE_REF_LEN: usize = 200;
pub const REVIEW_PERIOD_SECONDS: i64 = 7 * 24 * 60 * 60;

pub const USDC_DEVNET_MINT: anchor_lang::prelude::Pubkey =
    anchor_lang::prelude::pubkey!("4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU");
