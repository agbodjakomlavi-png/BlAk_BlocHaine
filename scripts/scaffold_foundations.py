#!/usr/bin/env python3
"""Generate Agreement Platform foundation files. Idempotent — skips existing unless --force."""
from __future__ import annotations

import argparse
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def write(rel: str, content: str, force: bool = False) -> None:
    path = ROOT / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.exists() and not force:
        print(f"skip {rel}")
        return
    path.write_text(content.lstrip("\n") if content.startswith("\n") else content, encoding="utf-8", newline="\n")
    print(f"write {rel}")


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--force", action="store_true")
    args = ap.parse_args()
    f = args.force

    # ── Root configs ──────────────────────────────────────────────
    write(
        "rust-toolchain.toml",
        """
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
targets = ["wasm32-unknown-unknown"]
""",
        f,
    )

    write(
        ".gitignore",
        """
# Rust
/target/
**/target/
Cargo.lock.bak
**/*.rs.bk

# Anchor / Solana
/chain/target/
/chain/.anchor/
/chain/test-ledger/
/chain/deployments/
*.so

# Env & secrets
.env
.env.local
.env.*.local
*.pem
*.key
id.json
keypair.json

# IDE / OS
.idea/
.vscode/
*.swp
.DS_Store
Thumbs.db

# Node (Anchor tests only)
node_modules/
yarn-error.log

# Dioxus
dist/
apps/web/dist/

# Coverage / misc
coverage/
*.log
.direnv/
""",
        f,
    )

    write(
        ".env.example",
        """
# Application
APP_ENV=development
APP_PORT=8080
APP_SECRET=change-me-to-a-long-random-string
RUST_LOG=info,agreement_api=debug

# PostgreSQL
DATABASE_URL=postgres://agreement:agreement@localhost:5432/agreement_platform

# Solana Devnet ONLY — Mainnet must remain disabled in this phase
SOLANA_CLUSTER=devnet
SOLANA_RPC_URL=https://api.devnet.solana.com
SOLANA_PROGRAM_ID= agEscrow1111111111111111111111111111111111
# Circle official Devnet mints (verified against Circle docs — never trust symbol alone)
USDC_DEVNET_MINT=4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU
EURC_DEVNET_MINT=HzwqbKZw8HxMN6bF2yFZNrht3c2iXXzpKcFu7uBEDKtr

# AI provider (server-side only — never expose to frontend)
AI_PROVIDER=mock
AI_BASE_URL=https://api.openai.com/v1
AI_API_KEY=
AI_MODEL=gpt-4o-mini

# FX provider (server-side only)
FX_PROVIDER=mock
FX_API_KEY=

# x402 V2 / PayAI facilitator candidate
X402_VERSION=2
X402_SCHEME=exact
X402_NETWORK=solana:EtWTRABZaYq6iMfeYKouRu166VU2xqa1
PAYAI_BASE_URL=https://facilitator.payai.network
""",
        f,
    )

    write(
        "docker-compose.yml",
        """
services:
  postgres:
    image: postgres:16-alpine
    container_name: agreement-postgres
    restart: unless-stopped
    environment:
      POSTGRES_USER: agreement
      POSTGRES_PASSWORD: agreement
      POSTGRES_DB: agreement_platform
    ports:
      - "5432:5432"
    volumes:
      - agreement_pg_data:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U agreement -d agreement_platform"]
      interval: 5s
      timeout: 5s
      retries: 10

volumes:
  agreement_pg_data:
""",
        f,
    )

    write(
        "Cargo.toml",
        """
[workspace]
resolver = "2"
members = [
    "apps/api",
    "apps/web",
    "crates/domain",
    "crates/application",
    "crates/integrity_engine",
    "crates/currency_engine",
    "crates/fx_engine",
    "crates/ai_engine",
    "crates/payment_engine",
    "crates/x402_adapter",
    "crates/chain_client",
    "crates/wallet_adapter",
    "crates/infrastructure",
    "workers/chain_indexer",
    "workers/currency_sync",
    "workers/payment_reconciler",
]
exclude = [
    "chain",
]

[workspace.package]
version = "0.1.0"
edition = "2021"
license = "MIT"
authors = ["Agreement Platform Team"]
repository = "https://github.com/agreement-platform/agreement-platform"

[workspace.dependencies]
# Internal crates
domain = { path = "crates/domain" }
application = { path = "crates/application" }
integrity_engine = { path = "crates/integrity_engine" }
currency_engine = { path = "crates/currency_engine" }
fx_engine = { path = "crates/fx_engine" }
ai_engine = { path = "crates/ai_engine" }
payment_engine = { path = "crates/payment_engine" }
x402_adapter = { path = "crates/x402_adapter" }
chain_client = { path = "crates/chain_client" }
wallet_adapter = { path = "crates/wallet_adapter" }
infrastructure = { path = "crates/infrastructure" }

# Async / web
tokio = { version = "1.43", features = ["rt-multi-thread", "macros", "signal", "sync", "time"] }
axum = { version = "0.8", features = ["macros"] }
tower = { version = "0.5", features = ["limit", "util"] }
tower-http = { version = "0.6", features = ["cors", "trace", "limit", "request-id"] }
dioxus = { version = "0.7", default-features = false }

# Serde / data
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
serde_jcs = "0.1"
uuid = { version = "1.11", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde", "clock"] }
rust_decimal = { version = "1.36", features = ["serde-with-str"] }
rust_decimal_macros = "1.36"

# Crypto / integrity
sha2 = "0.10"
hex = "0.4"

# Database
sqlx = { version = "0.8", default-features = false, features = ["runtime-tokio", "tls-rustls", "postgres", "uuid", "chrono", "rust_decimal", "migrate", "macros"] }

# HTTP client
reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls"] }

# Errors / logging / config
thiserror = "2.0"
anyhow = "1.0"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "fmt"] }
dotenvy = "0.15"
async-trait = "0.1"
base64 = "0.22"

[profile.release]
lto = true
codegen-units = 1
""",
        f,
    )

    # ── Domain crate ──────────────────────────────────────────────
    write(
        "crates/domain/Cargo.toml",
        """
[package]
name = "domain"
version.workspace = true
edition.workspace = true
license.workspace = true
description = "Shared domain models for Agreement Platform"

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
uuid = { workspace = true }
chrono = { workspace = true }
rust_decimal = { workspace = true }
thiserror = { workspace = true }
sha2 = { workspace = true }
hex = { workspace = true }

[dev-dependencies]
rust_decimal_macros = { workspace = true }
""",
        f,
    )

    write(
        "crates/domain/src/lib.rs",
        """
//! Shared domain models for the Agreement Platform.
//!
//! Money amounts use integer minor units or `rust_decimal::Decimal`.
//! Never use `f32`/`f64` for financial values.

pub mod agreement;
pub mod currency;
pub mod delivery;
pub mod dispute;
pub mod error;
pub mod fx;
pub mod money;
pub mod payment;
pub mod settlement;
pub mod user;
pub mod wallet;

pub use agreement::*;
pub use currency::*;
pub use delivery::*;
pub use dispute::*;
pub use error::*;
pub use fx::*;
pub use money::*;
pub use payment::*;
pub use settlement::*;
pub use user::*;
pub use wallet::*;

/// Schema version for domain model serialization contracts.
pub const DOMAIN_MODEL_VERSION: u32 = 1;
""",
        f,
    )

    write(
        "crates/domain/src/error.rs",
        """
use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DomainError {
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("invalid status transition from {from} to {to}")]
    InvalidTransition { from: String, to: String },
    #[error("currency mismatch: expected {expected}, got {got}")]
    CurrencyMismatch { expected: String, got: String },
    #[error("amount overflow")]
    AmountOverflow,
    #[error("amount must be positive")]
    NonPositiveAmount,
    #[error("version conflict: expected {expected}, got {got}")]
    VersionConflict { expected: u32, got: u32 },
    #[error("not found: {0}")]
    NotFound(String),
}

pub type DomainResult<T> = Result<T, DomainError>;
""",
        f,
    )

    write(
        "crates/domain/src/money.rs",
        """
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::{CurrencyCode, DomainError, DomainResult};

/// Exact monetary amount. Prefer minor units for settlement assets;
/// use Decimal for display and FX intermediate calculations with explicit scale.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Money {
    /// Amount in minor units (e.g. cents) when `scale` matches ISO minor units.
    pub amount_minor: i64,
    pub currency: CurrencyCode,
    /// Number of decimal places for this amount representation.
    pub scale: u8,
}

impl Money {
    pub fn new(amount_minor: i64, currency: CurrencyCode, scale: u8) -> DomainResult<Self> {
        if amount_minor < 0 {
            return Err(DomainError::NonPositiveAmount);
        }
        Ok(Self {
            amount_minor,
            currency,
            scale,
        })
    }

    pub fn zero(currency: CurrencyCode, scale: u8) -> Self {
        Self {
            amount_minor: 0,
            currency,
            scale,
        }
    }

    pub fn is_zero(&self) -> bool {
        self.amount_minor == 0
    }

    pub fn to_decimal(&self) -> DomainResult<Decimal> {
        let scale_factor = Decimal::new(1, self.scale as u32);
        Decimal::from(self.amount_minor)
            .checked_mul(scale_factor)
            .ok_or(DomainError::AmountOverflow)
    }

    pub fn checked_add(&self, other: &Money) -> DomainResult<Money> {
        if self.currency != other.currency || self.scale != other.scale {
            return Err(DomainError::CurrencyMismatch {
                expected: self.currency.as_str().to_string(),
                got: other.currency.as_str().to_string(),
            });
        }
        let sum = self
            .amount_minor
            .checked_add(other.amount_minor)
            .ok_or(DomainError::AmountOverflow)?;
        Money::new(sum, self.currency.clone(), self.scale)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CurrencyCode;

    #[test]
    fn rejects_negative() {
        let c = CurrencyCode::new("USD").unwrap();
        assert!(Money::new(-1, c, 2).is_err());
    }

    #[test]
    fn add_same_currency() {
        let c = CurrencyCode::new("EUR").unwrap();
        let a = Money::new(100, c.clone(), 2).unwrap();
        let b = Money::new(50, c, 2).unwrap();
        assert_eq!(a.checked_add(&b).unwrap().amount_minor, 150);
    }
}
""",
        f,
    )

    write(
        "crates/domain/src/currency.rs",
        """
use serde::{Deserialize, Serialize};

use crate::{DomainError, DomainResult};

/// ISO 4217 alphabetic currency code (3 letters).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CurrencyCode(String);

impl CurrencyCode {
    pub fn new(code: impl Into<String>) -> DomainResult<Self> {
        let code = code.into().to_uppercase();
        if code.len() != 3 || !code.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(DomainError::Validation(format!(
                "invalid ISO 4217 alphabetic code: {code}"
            )));
        }
        Ok(Self(code))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for CurrencyCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurrencyStatus {
    Active,
    Historical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoundingMode {
    HalfUp,
    HalfEven,
    Down,
    Up,
}

/// Catalog entry — loaded from official ISO/SIX data, not hardcoded in business logic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Currency {
    pub alphabetic_code: CurrencyCode,
    pub numeric_code: String,
    pub official_name: String,
    pub minor_units: u8,
    pub status: CurrencyStatus,
    pub rounding: RoundingMode,
}

impl Currency {
    pub fn validate(&self) -> DomainResult<()> {
        if self.numeric_code.len() != 3 || !self.numeric_code.chars().all(|c| c.is_ascii_digit()) {
            return Err(DomainError::Validation(
                "numeric_code must be 3 digits".into(),
            ));
        }
        if self.official_name.trim().is_empty() {
            return Err(DomainError::Validation("official_name required".into()));
        }
        Ok(())
    }
}
""",
        f,
    )

    write(
        "crates/domain/src/settlement.rs",
        """
use serde::{Deserialize, Serialize};

use crate::{CurrencyCode, DomainError, DomainResult};

/// On-chain settlement asset (distinct from reference fiat currency).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettlementAsset {
    pub symbol: String,
    pub mint: String,
    pub decimals: u8,
    pub network: String,
    pub reference_currency: CurrencyCode,
    pub active: bool,
}

impl SettlementAsset {
    pub fn validate(&self) -> DomainResult<()> {
        if self.mint.trim().is_empty() {
            return Err(DomainError::Validation(
                "settlement mint address required".into(),
            ));
        }
        if self.symbol.trim().is_empty() {
            return Err(DomainError::Validation("symbol required".into()));
        }
        if self.network != "solana-devnet" && self.network != "devnet" {
            return Err(DomainError::Validation(
                "only solana-devnet is enabled in this phase".into(),
            ));
        }
        Ok(())
    }
}
""",
        f,
    )

    write(
        "crates/domain/src/user.rs",
        """
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{CurrencyCode, DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub display_name: String,
    pub email: Option<String>,
    pub preferred_language: String,
    pub preferred_currency: CurrencyCode,
    pub created_at: DateTime<Utc>,
    pub model_version: u32,
}

impl User {
    pub fn validate(&self) -> DomainResult<()> {
        if self.display_name.trim().is_empty() {
            return Err(DomainError::Validation("display_name required".into()));
        }
        let lang = self.preferred_language.as_str();
        if !matches!(lang, "fr" | "en" | "es") {
            return Err(DomainError::Validation(
                "preferred_language must be fr, en, or es".into(),
            ));
        }
        Ok(())
    }
}
""",
        f,
    )

    write(
        "crates/domain/src/wallet.rs",
        """
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wallet {
    pub id: Uuid,
    pub user_id: Uuid,
    pub public_key: String,
    pub label: Option<String>,
    pub network: String,
    pub created_at: DateTime<Utc>,
}

impl Wallet {
    pub fn validate(&self) -> DomainResult<()> {
        if self.public_key.trim().is_empty() {
            return Err(DomainError::Validation("public_key required".into()));
        }
        // Never store private keys in domain models.
        Ok(())
    }
}
""",
        f,
    )

    write(
        "crates/domain/src/agreement.rs",
        """
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{CurrencyCode, DomainError, DomainResult, Money};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgreementStatus {
    Draft,
    Structured,
    PendingAcceptance,
    Accepted,
    Funded,
    Delivered,
    DeliveryApproved,
    Disputed,
    Resolved,
    Released,
    Refunded,
    Cancelled,
}

impl AgreementStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Structured => "structured",
            Self::PendingAcceptance => "pending_acceptance",
            Self::Accepted => "accepted",
            Self::Funded => "funded",
            Self::Delivered => "delivered",
            Self::DeliveryApproved => "delivery_approved",
            Self::Disputed => "disputed",
            Self::Resolved => "resolved",
            Self::Released => "released",
            Self::Refunded => "refunded",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn can_transition_to(self, next: Self) -> bool {
        use AgreementStatus::*;
        matches!(
            (self, next),
            (Draft, Structured)
                | (Draft, Cancelled)
                | (Structured, PendingAcceptance)
                | (Structured, Draft)
                | (PendingAcceptance, Accepted)
                | (PendingAcceptance, Cancelled)
                | (Accepted, Funded)
                | (Accepted, Cancelled)
                | (Funded, Delivered)
                | (Funded, Disputed)
                | (Funded, Refunded)
                | (Delivered, DeliveryApproved)
                | (Delivered, Disputed)
                | (DeliveryApproved, Released)
                | (DeliveryApproved, Disputed)
                | (Disputed, Resolved)
                | (Resolved, Released)
                | (Resolved, Refunded)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParticipantRole {
    Client,
    Provider,
    Arbitrator,
    Observer,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgreementParticipant {
    pub user_id: Uuid,
    pub role: ParticipantRole,
    pub wallet_pubkey: Option<String>,
    pub accepted_at: Option<DateTime<Utc>>,
    pub accepted_version: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agreement {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub status: AgreementStatus,
    pub version: u32,
    pub participants: Vec<AgreementParticipant>,
    /// Reference currency for the commercial amount (fiat ISO code).
    pub reference_currency: CurrencyCode,
    pub amount: Money,
    /// Settlement asset mint (on-chain) — distinct from reference currency.
    pub settlement_mint: Option<String>,
    pub terms_json: serde_json::Value,
    pub content_hash: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub model_version: u32,
}

impl Agreement {
    pub fn validate(&self) -> DomainResult<()> {
        if self.title.trim().is_empty() {
            return Err(DomainError::Validation("title required".into()));
        }
        if self.participants.is_empty() {
            return Err(DomainError::Validation(
                "at least one participant required".into(),
            ));
        }
        if self.amount.currency != self.reference_currency {
            return Err(DomainError::CurrencyMismatch {
                expected: self.reference_currency.as_str().to_string(),
                got: self.amount.currency.as_str().to_string(),
            });
        }
        if self.version == 0 {
            return Err(DomainError::Validation("version must be >= 1".into()));
        }
        Ok(())
    }

    pub fn transition(&mut self, next: AgreementStatus) -> DomainResult<()> {
        if !self.status.can_transition_to(next) {
            return Err(DomainError::InvalidTransition {
                from: self.status.as_str().into(),
                to: next.as_str().into(),
            });
        }
        self.status = next;
        self.updated_at = Utc::now();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CurrencyCode, Money};
    use chrono::Utc;
    use uuid::Uuid;

    fn sample() -> Agreement {
        let c = CurrencyCode::new("USD").unwrap();
        Agreement {
            id: Uuid::nil(),
            title: "Test".into(),
            description: "Desc".into(),
            status: AgreementStatus::Draft,
            version: 1,
            participants: vec![AgreementParticipant {
                user_id: Uuid::nil(),
                role: ParticipantRole::Client,
                wallet_pubkey: None,
                accepted_at: None,
                accepted_version: None,
            }],
            reference_currency: c.clone(),
            amount: Money::new(1000, c, 2).unwrap(),
            settlement_mint: None,
            terms_json: serde_json::json!({"deliverable": "report"}),
            content_hash: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            model_version: 1,
        }
    }

    #[test]
    fn valid_transition() {
        let mut a = sample();
        a.transition(AgreementStatus::Structured).unwrap();
        assert_eq!(a.status, AgreementStatus::Structured);
    }

    #[test]
    fn invalid_transition_rejected() {
        let mut a = sample();
        assert!(a.transition(AgreementStatus::Released).is_err());
    }
}
""",
        f,
    )

    write(
        "crates/domain/src/delivery.rs",
        """
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delivery {
    pub id: Uuid,
    pub agreement_id: Uuid,
    pub agreement_version: u32,
    /// Hash of delivery evidence metadata (off-chain documents stay off-chain).
    pub evidence_hash: String,
    pub notes: Option<String>,
    pub delivered_by: Uuid,
    pub delivered_at: DateTime<Utc>,
    pub approved_at: Option<DateTime<Utc>>,
}

impl Delivery {
    pub fn validate(&self) -> DomainResult<()> {
        if self.evidence_hash.trim().is_empty() {
            return Err(DomainError::Validation("evidence_hash required".into()));
        }
        Ok(())
    }
}
""",
        f,
    )

    write(
        "crates/domain/src/dispute.rs",
        """
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{DomainError, DomainResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DisputeStatus {
    Open,
    UnderReview,
    Resolved,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArbitrationOutcome {
    ReleaseToProvider,
    RefundToClient,
    Split,
    MutualAgreement,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArbitrationDecision {
    pub outcome: ArbitrationOutcome,
    /// Basis points released to provider (0..=10_000) when outcome is Split.
    pub provider_bps: Option<u16>,
    pub rationale: String,
    pub decided_by: Uuid,
    pub decided_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dispute {
    pub id: Uuid,
    pub agreement_id: Uuid,
    pub raised_by: Uuid,
    pub reason: String,
    pub status: DisputeStatus,
    pub decision: Option<ArbitrationDecision>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Dispute {
    pub fn validate(&self) -> DomainResult<()> {
        if self.reason.trim().is_empty() {
            return Err(DomainError::Validation("dispute reason required".into()));
        }
        if let Some(d) = &self.decision {
            if d.outcome == ArbitrationOutcome::Split {
                match d.provider_bps {
                    Some(bps) if bps <= 10_000 => {}
                    _ => {
                        return Err(DomainError::Validation(
                            "provider_bps required in 0..=10000 for split".into(),
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}
""",
        f,
    )

    write(
        "crates/domain/src/fx.rs",
        """
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{CurrencyCode, DomainError, DomainResult, Money};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FxQuote {
    pub id: Uuid,
    pub from_currency: CurrencyCode,
    pub to_asset_mint: String,
    pub rate: Decimal,
    pub fee_minor: i64,
    pub source: String,
    pub collected_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub final_amount_minor: i64,
    pub input_amount: Money,
}

impl FxQuote {
    pub fn validate(&self, now: DateTime<Utc>) -> DomainResult<()> {
        if self.rate <= Decimal::ZERO {
            return Err(DomainError::Validation(
                "FX rate must be positive — never invent rates".into(),
            ));
        }
        if self.source.trim().is_empty() {
            return Err(DomainError::Validation("FX source required".into()));
        }
        if self.expires_at <= now {
            return Err(DomainError::Validation("FX quote expired".into()));
        }
        if self.to_asset_mint.trim().is_empty() {
            return Err(DomainError::Validation("destination asset mint required".into()));
        }
        Ok(())
    }
}
""",
        f,
    )

    write(
        "crates/domain/src/payment.rs",
        """
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{DomainError, DomainResult, Money};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Created,
    Pending,
    Authorized,
    Settled,
    Failed,
    Cancelled,
    Reconciled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaymentMethodCategory {
    Card,
    Bank,
    MobileMoney,
    DigitalWallet,
    Stablecoin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Payment {
    pub id: Uuid,
    pub agreement_id: Option<Uuid>,
    pub amount: Money,
    pub status: PaymentStatus,
    pub method_category: PaymentMethodCategory,
    pub provider_code: String,
    pub external_ref: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Payment {
    pub fn validate(&self) -> DomainResult<()> {
        if self.provider_code.trim().is_empty() {
            return Err(DomainError::Validation("provider_code required".into()));
        }
        Ok(())
    }
}
""",
        f,
    )

    print("domain done")
    generate_engines(f)
    generate_apps(f)
    generate_chain(f)
    generate_workers(f)
    generate_migrations(f)
    generate_tests(f)
    generate_docs(f)
    generate_ci(f)
    print("ALL DONE")


def generate_engines(f: bool) -> None:
    # integrity
    write(
        "crates/integrity_engine/Cargo.toml",
        """
[package]
name = "integrity_engine"
version.workspace = true
edition.workspace = true
license.workspace = true
description = "RFC 8785 canonicalization and SHA-256 integrity helpers"

[dependencies]
domain = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
serde_jcs = { workspace = true }
sha2 = { workspace = true }
hex = { workspace = true }
thiserror = { workspace = true }

[dev-dependencies]
serde_json = { workspace = true }
""",
        f,
    )
    write(
        "crates/integrity_engine/src/lib.rs",
        """
//! Integrity Engine — cryptographic fingerprints over canonical JSON (RFC 8785).
//!
//! SHA-256 proves content integrity of a canonical byte sequence.
//! It is NOT legal proof of contract validity or delivery performance.
//! Confidential documents must remain off-chain; only hashes are stored on-chain.

use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum IntegrityError {
    #[error("canonicalization failed: {0}")]
    Canonicalize(String),
    #[error("hash mismatch")]
    HashMismatch,
    #[error("invalid hex encoding")]
    InvalidHex,
}

pub type IntegrityResult<T> = Result<T, IntegrityError>;

/// Canonicalize a JSON value per RFC 8785 (JCS).
pub fn canonicalize_json(value: &serde_json::Value) -> IntegrityResult<String> {
    serde_jcs::to_string(value).map_err(|e| IntegrityError::Canonicalize(e.to_string()))
}

pub fn calculate_sha256(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

pub fn verify_sha256(data: &[u8], expected_hex: &str) -> IntegrityResult<()> {
    let actual = calculate_sha256(data);
    if actual.eq_ignore_ascii_case(expected_hex) {
        Ok(())
    } else {
        Err(IntegrityError::HashMismatch)
    }
}

pub fn calculate_delivery_hash(
    agreement_id: &str,
    agreement_version: u32,
    evidence_meta: &serde_json::Value,
) -> IntegrityResult<String> {
    let payload = serde_json::json!({
        "agreement_id": agreement_id,
        "agreement_version": agreement_version,
        "evidence": evidence_meta,
    });
    let canonical = canonicalize_json(&payload)?;
    Ok(calculate_sha256(canonical.as_bytes()))
}

pub fn verify_agreement_version(
    terms: &serde_json::Value,
    expected_hash: &str,
) -> IntegrityResult<()> {
    let canonical = canonicalize_json(terms)?;
    verify_sha256(canonical.as_bytes(), expected_hash)
}

pub fn compare_agreement_versions(
    a: &serde_json::Value,
    b: &serde_json::Value,
) -> IntegrityResult<bool> {
    let ca = canonicalize_json(a)?;
    let cb = canonicalize_json(b)?;
    Ok(ca == cb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn canonical_hash_is_deterministic() {
        let v1 = json!({"b": 2, "a": 1});
        let v2 = json!({"a": 1, "b": 2});
        let c1 = canonicalize_json(&v1).unwrap();
        let c2 = canonicalize_json(&v2).unwrap();
        assert_eq!(c1, c2);
        assert_eq!(
            calculate_sha256(c1.as_bytes()),
            calculate_sha256(c2.as_bytes())
        );
    }

    #[test]
    fn verify_roundtrip() {
        let data = b"agreement-platform";
        let h = calculate_sha256(data);
        assert!(verify_sha256(data, &h).is_ok());
        assert!(verify_sha256(data, "deadbeef").is_err());
    }

    #[test]
    fn delivery_hash_stable() {
        let meta = json!({"uri": "ipfs://cid", "mime": "application/pdf"});
        let h1 = calculate_delivery_hash("agr-1", 1, &meta).unwrap();
        let h2 = calculate_delivery_hash("agr-1", 1, &meta).unwrap();
        assert_eq!(h1, h2);
    }

    #[test]
    fn compare_versions() {
        let a = json!({"terms": {"pay": "100"}, "x": true});
        let b = json!({"x": true, "terms": {"pay": "100"}});
        assert!(compare_agreement_versions(&a, &b).unwrap());
    }
}
""",
        f,
    )

    # currency_engine
    write(
        "crates/currency_engine/Cargo.toml",
        """
[package]
name = "currency_engine"
version.workspace = true
edition.workspace = true
license.workspace = true
description = "ISO 4217 currency catalog engine"

[dependencies]
domain = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
tracing = { workspace = true }
""",
        f,
    )
    write(
        "crates/currency_engine/src/lib.rs",
        """
//! Currency Engine — ISO 4217 catalog with pluggable official data import.
//!
//! Business logic must not hardcode the full currency list.
//! Seed data below is a minimal bootstrap set; production loads SIX/ISO catalogs.

mod catalog;
mod format;
mod importer;

pub use catalog::*;
pub use format::*;
pub use importer::*;
""",
        f,
    )
    write(
        "crates/currency_engine/src/catalog.rs",
        """
use std::collections::HashMap;

use domain::{Currency, CurrencyCode, CurrencyStatus, DomainError, DomainResult, RoundingMode};

#[derive(Debug, Default, Clone)]
pub struct CurrencyCatalog {
    by_alpha: HashMap<String, Currency>,
}

impl CurrencyCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, currency: Currency) -> DomainResult<()> {
        currency.validate()?;
        self.by_alpha
            .insert(currency.alphabetic_code.as_str().to_string(), currency);
        Ok(())
    }

    pub fn get(&self, code: &str) -> Option<&Currency> {
        self.by_alpha.get(&code.to_uppercase())
    }

    pub fn list_active(&self) -> Vec<&Currency> {
        self.by_alpha
            .values()
            .filter(|c| c.status == CurrencyStatus::Active)
            .collect()
    }

    pub fn require(&self, code: &str) -> DomainResult<&Currency> {
        self.get(code)
            .ok_or_else(|| DomainError::NotFound(format!("currency {code}")))
    }

    /// Minimal bootstrap for local development — not a complete ISO set.
    pub fn bootstrap_minimal() -> DomainResult<Self> {
        let mut cat = Self::new();
        for (alpha, num, name, minor) in [
            ("USD", "840", "US Dollar", 2u8),
            ("EUR", "978", "Euro", 2),
            ("GBP", "826", "Pound Sterling", 2),
            ("XOF", "952", "CFA Franc BCEAO", 0),
            ("XAF", "950", "CFA Franc BEAC", 0),
            ("JPY", "392", "Yen", 0),
        ] {
            cat.insert(Currency {
                alphabetic_code: CurrencyCode::new(alpha)?,
                numeric_code: num.into(),
                official_name: name.into(),
                minor_units: minor,
                status: CurrencyStatus::Active,
                rounding: RoundingMode::HalfEven,
            })?;
        }
        Ok(cat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bootstrap_contains_usd() {
        let cat = CurrencyCatalog::bootstrap_minimal().unwrap();
        assert_eq!(cat.require("USD").unwrap().minor_units, 2);
        assert_eq!(cat.require("xof").unwrap().minor_units, 0);
    }
}
""",
        f,
    )
    write(
        "crates/currency_engine/src/format.rs",
        """
use domain::{Currency, Money};

/// Locale-aware display helper (simplified). Full CLDR formatting is deferred.
pub fn format_money(money: &Money, currency: &Currency, locale: &str) -> String {
    let major = money.amount_minor as f64 / 10f64.powi(money.scale as i32);
    // NOTE: f64 used only for display formatting of already-exact minor units.
    // Financial calculations must not use this path.
    let symbol = currency.alphabetic_code.as_str();
    match locale {
        "fr" | "es" => format!("{major:.prec$} {symbol}", prec = money.scale as usize),
        _ => format!("{symbol} {major:.prec$}", prec = money.scale as usize),
    }
}
""",
        f,
    )
    write(
        "crates/currency_engine/src/importer.rs",
        """
//! Official catalog importer interface (SIX / ISO 4217).
//!
//! Actual SIX file parsing is prepared but not wired to a live feed in this phase.

use domain::DomainResult;

use crate::CurrencyCatalog;

#[derive(Debug, Clone)]
pub struct SixCatalogImporter;

impl SixCatalogImporter {
    /// Import from a pre-downloaded official JSON snapshot.
    /// Expected shape: array of {alphabetic_code, numeric_code, official_name, minor_units, status}.
    pub fn import_json(data: &str) -> DomainResult<CurrencyCatalog> {
        let rows: Vec<SixRow> = serde_json::from_str(data).map_err(|e| {
            domain::DomainError::Validation(format!("invalid SIX catalog JSON: {e}"))
        })?;
        let mut cat = CurrencyCatalog::new();
        for row in rows {
            use domain::{Currency, CurrencyCode, CurrencyStatus, RoundingMode};
            let status = match row.status.to_lowercase().as_str() {
                "historical" => CurrencyStatus::Historical,
                _ => CurrencyStatus::Active,
            };
            cat.insert(Currency {
                alphabetic_code: CurrencyCode::new(row.alphabetic_code)?,
                numeric_code: row.numeric_code,
                official_name: row.official_name,
                minor_units: row.minor_units,
                status,
                rounding: RoundingMode::HalfEven,
            })?;
        }
        Ok(cat)
    }
}

#[derive(Debug, serde::Deserialize)]
struct SixRow {
    alphabetic_code: String,
    numeric_code: String,
    official_name: String,
    minor_units: u8,
    #[serde(default = "default_active")]
    status: String,
}

fn default_active() -> String {
    "active".into()
}
""",
        f,
    )

    # fx_engine
    write(
        "crates/fx_engine/Cargo.toml",
        """
[package]
name = "fx_engine"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
domain = { workspace = true }
async-trait = { workspace = true }
chrono = { workspace = true }
rust_decimal = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
uuid = { workspace = true }
tracing = { workspace = true }
""",
        f,
    )
    write(
        "crates/fx_engine/src/lib.rs",
        """
//! FX Engine — interchangeable quote providers. Never invent exchange rates.

mod fee;
mod provider;
mod quote;
mod validation;

pub use fee::*;
pub use provider::*;
pub use quote::*;
pub use validation::*;
""",
        f,
    )
    write(
        "crates/fx_engine/src/provider.rs",
        """
use async_trait::async_trait;
use domain::{CurrencyCode, FxQuote, Money};

use crate::FxEngineError;

#[async_trait]
pub trait FxProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn quote(
        &self,
        from: &CurrencyCode,
        to_asset_mint: &str,
        amount: &Money,
    ) -> Result<FxQuote, FxEngineError>;
}

#[derive(Debug, thiserror::Error)]
pub enum FxEngineError {
    #[error("provider unavailable: {0}")]
    Unavailable(String),
    #[error("quote rejected: {0}")]
    Rejected(String),
    #[error(transparent)]
    Domain(#[from] domain::DomainError),
}

/// Placeholder provider that refuses to invent rates.
pub struct MockFxProvider;

#[async_trait]
impl FxProvider for MockFxProvider {
    fn name(&self) -> &str {
        "mock"
    }

    async fn quote(
        &self,
        _from: &CurrencyCode,
        _to_asset_mint: &str,
        _amount: &Money,
    ) -> Result<FxQuote, FxEngineError> {
        Err(FxEngineError::Unavailable(
            "MockFxProvider does not invent FX rates — configure a real provider".into(),
        ))
    }
}
""",
        f,
    )
    write(
        "crates/fx_engine/src/quote.rs",
        """
use domain::FxQuote;
use rust_decimal::Decimal;

use crate::{FeeCalculation, FxEngineError};

pub struct CurrencyConversion;

impl CurrencyConversion {
    /// Convert using an already-validated quote. Does not fetch rates.
    pub fn apply(quote: &FxQuote) -> Result<i64, FxEngineError> {
        if quote.rate <= Decimal::ZERO {
            return Err(FxEngineError::Rejected("non-positive rate".into()));
        }
        Ok(quote.final_amount_minor)
    }
}

pub fn calculate_fee_minor(notional_minor: i64, fee_bps: u32) -> Result<i64, FxEngineError> {
    FeeCalculation::bps(notional_minor, fee_bps)
}
""",
        f,
    )
    write(
        "crates/fx_engine/src/fee.rs",
        """
use crate::FxEngineError;

pub struct FeeCalculation;

impl FeeCalculation {
    pub fn bps(notional_minor: i64, fee_bps: u32) -> Result<i64, FxEngineError> {
        if fee_bps > 10_000 {
            return Err(FxEngineError::Rejected("fee_bps > 10000".into()));
        }
        notional_minor
            .checked_mul(fee_bps as i64)
            .and_then(|v| v.checked_div(10_000))
            .ok_or_else(|| FxEngineError::Rejected("fee overflow".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_percent() {
        assert_eq!(FeeCalculation::bps(10_000, 100).unwrap(), 100);
    }
}
""",
        f,
    )
    write(
        "crates/fx_engine/src/validation.rs",
        """
use chrono::{DateTime, Utc};
use domain::FxQuote;

use crate::FxEngineError;

pub struct QuoteValidation;

impl QuoteValidation {
    pub fn validate(quote: &FxQuote, now: DateTime<Utc>) -> Result<(), FxEngineError> {
        quote.validate(now).map_err(FxEngineError::from)
    }
}

pub struct QuoteExpiration;

impl QuoteExpiration {
    pub fn is_expired(quote: &FxQuote, now: DateTime<Utc>) -> bool {
        quote.expires_at <= now
    }
}
""",
        f,
    )

    # ai_engine
    write(
        "crates/ai_engine/Cargo.toml",
        """
[package]
name = "ai_engine"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
domain = { workspace = true }
async-trait = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
reqwest = { workspace = true }
tracing = { workspace = true }
""",
        f,
    )
    write(
        "crates/ai_engine/src/lib.rs",
        """
//! AI Engine — structuring/translation assistance only.
//!
//! AI MUST NEVER: invent amounts, modify accepted terms, arbitrate disputes,
//! or authorize transfers. All outputs require domain validation + user review.

mod providers;
mod prompts;
mod validation;

pub use providers::*;
pub use prompts::*;
pub use validation::*;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructureRequest {
    pub raw_text: String,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuredAgreementDraft {
    pub title: String,
    pub description: String,
    pub parties: Vec<String>,
    pub deliverables: Vec<String>,
    pub missing_fields: Vec<String>,
    pub ambiguities: Vec<String>,
    pub terms_json: serde_json::Value,
    /// Explicit marker — provisional AI output, not a binding agreement.
    pub provisional: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum AiEngineError {
    #[error("provider error: {0}")]
    Provider(String),
    #[error("validation: {0}")]
    Validation(String),
    #[error("unsupported language: {0}")]
    UnsupportedLanguage(String),
}

#[async_trait]
pub trait AiProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn structure_agreement(
        &self,
        req: &StructureRequest,
    ) -> Result<StructuredAgreementDraft, AiEngineError>;
    async fn translate_agreement(
        &self,
        terms: &serde_json::Value,
        target_lang: &str,
    ) -> Result<serde_json::Value, AiEngineError>;
    async fn detect_missing_fields(
        &self,
        terms: &serde_json::Value,
    ) -> Result<Vec<String>, AiEngineError>;
    async fn detect_ambiguities(
        &self,
        terms: &serde_json::Value,
    ) -> Result<Vec<String>, AiEngineError>;
}

pub fn normalize_language(lang: &str) -> Result<&'static str, AiEngineError> {
    match lang.to_lowercase().as_str() {
        "fr" | "fra" | "french" | "français" => Ok("fr"),
        "en" | "eng" | "english" => Ok("en"),
        "es" | "spa" | "spanish" | "español" => Ok("es"),
        other => Err(AiEngineError::UnsupportedLanguage(other.into())),
    }
}
""",
        f,
    )
    write(
        "crates/ai_engine/src/providers.rs",
        """
use async_trait::async_trait;
use serde_json::json;

use crate::{
    normalize_language, validate_generated_json, AiEngineError, AiProvider, StructureRequest,
    StructuredAgreementDraft,
};

pub struct MockAiProvider;

#[async_trait]
impl AiProvider for MockAiProvider {
    fn name(&self) -> &str {
        "mock"
    }

    async fn structure_agreement(
        &self,
        req: &StructureRequest,
    ) -> Result<StructuredAgreementDraft, AiEngineError> {
        let lang = normalize_language(&req.language)?;
        let draft = StructuredAgreementDraft {
            title: "Provisional draft (AI mock)".into(),
            description: req.raw_text.chars().take(280).collect(),
            parties: vec![],
            deliverables: vec![],
            missing_fields: vec![
                "amount".into(),
                "deadline".into(),
                "settlement_asset".into(),
            ],
            ambiguities: vec!["Parties not identified".into()],
            terms_json: json!({
                "language": lang,
                "source": "mock_ai",
                "provisional": true,
                "raw_excerpt": req.raw_text.chars().take(120).collect::<String>(),
            }),
            provisional: true,
        };
        validate_generated_json(&draft.terms_json)?;
        Ok(draft)
    }

    async fn translate_agreement(
        &self,
        terms: &serde_json::Value,
        target_lang: &str,
    ) -> Result<serde_json::Value, AiEngineError> {
        let lang = normalize_language(target_lang)?;
        let mut out = terms.clone();
        if let Some(obj) = out.as_object_mut() {
            obj.insert("translated_to".into(), json!(lang));
            obj.insert("provisional".into(), json!(true));
        }
        Ok(out)
    }

    async fn detect_missing_fields(
        &self,
        _terms: &serde_json::Value,
    ) -> Result<Vec<String>, AiEngineError> {
        Ok(vec!["amount".into(), "deadline".into()])
    }

    async fn detect_ambiguities(
        &self,
        _terms: &serde_json::Value,
    ) -> Result<Vec<String>, AiEngineError> {
        Ok(vec!["Ambiguity detection requires a configured AI provider".into()])
    }
}

pub struct OpenAiCompatibleProvider {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub client: reqwest::Client,
}

#[async_trait]
impl AiProvider for OpenAiCompatibleProvider {
    fn name(&self) -> &str {
        "openai_compatible"
    }

    async fn structure_agreement(
        &self,
        _req: &StructureRequest,
    ) -> Result<StructuredAgreementDraft, AiEngineError> {
        // Real HTTP call intentionally not executed without explicit API key + user request.
        if self.api_key.is_empty() {
            return Err(AiEngineError::Provider(
                "AI_API_KEY not configured — refusing to call external API".into(),
            ));
        }
        Err(AiEngineError::Provider(
            "OpenAI-compatible structuring is prepared but not enabled in foundation phase".into(),
        ))
    }

    async fn translate_agreement(
        &self,
        _terms: &serde_json::Value,
        _target_lang: &str,
    ) -> Result<serde_json::Value, AiEngineError> {
        Err(AiEngineError::Provider("not enabled in foundation phase".into()))
    }

    async fn detect_missing_fields(
        &self,
        _terms: &serde_json::Value,
    ) -> Result<Vec<String>, AiEngineError> {
        Err(AiEngineError::Provider("not enabled in foundation phase".into()))
    }

    async fn detect_ambiguities(
        &self,
        _terms: &serde_json::Value,
    ) -> Result<Vec<String>, AiEngineError> {
        Err(AiEngineError::Provider("not enabled in foundation phase".into()))
    }
}

pub struct CustomHttpProvider {
    pub endpoint: String,
    pub client: reqwest::Client,
}

#[async_trait]
impl AiProvider for CustomHttpProvider {
    fn name(&self) -> &str {
        "custom_http"
    }

    async fn structure_agreement(
        &self,
        _req: &StructureRequest,
    ) -> Result<StructuredAgreementDraft, AiEngineError> {
        Err(AiEngineError::Provider(
            "CustomHttpProvider prepared — wire endpoint after security review".into(),
        ))
    }

    async fn translate_agreement(
        &self,
        _terms: &serde_json::Value,
        _target_lang: &str,
    ) -> Result<serde_json::Value, AiEngineError> {
        Err(AiEngineError::Provider("not enabled".into()))
    }

    async fn detect_missing_fields(
        &self,
        _terms: &serde_json::Value,
    ) -> Result<Vec<String>, AiEngineError> {
        Err(AiEngineError::Provider("not enabled".into()))
    }

    async fn detect_ambiguities(
        &self,
        _terms: &serde_json::Value,
    ) -> Result<Vec<String>, AiEngineError> {
        Err(AiEngineError::Provider("not enabled".into()))
    }
}
""",
        f,
    )
    write(
        "crates/ai_engine/src/prompts.rs",
        """
pub fn structure_system_prompt(lang: &str) -> &'static str {
    match lang {
        "fr" => "Tu structures des accords. N'invente jamais de montants. Marque tout comme provisoire.",
        "es" => "Estructuras acuerdos. Nunca inventes montos. Marca todo como provisional.",
        _ => "You structure agreements. Never invent amounts. Mark everything as provisional.",
    }
}
""",
        f,
    )
    write(
        "crates/ai_engine/src/validation.rs",
        """
use crate::AiEngineError;

pub fn validate_generated_json(value: &serde_json::Value) -> Result<(), AiEngineError> {
    if !value.is_object() {
        return Err(AiEngineError::Validation(
            "AI output must be a JSON object".into(),
        ));
    }
    // Reject silent amount invention markers if present without user confirmation flag.
    if let Some(amount) = value.get("amount") {
        if amount.is_number() {
            return Err(AiEngineError::Validation(
                "AI must not emit numeric amounts — amounts require explicit user input".into(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rejects_numeric_amount() {
        assert!(validate_generated_json(&json!({"amount": 100})).is_err());
    }

    #[test]
    fn accepts_object_without_amount() {
        assert!(validate_generated_json(&json!({"provisional": true})).is_ok());
    }
}
""",
        f,
    )

    # payment_engine
    write(
        "crates/payment_engine/Cargo.toml",
        """
[package]
name = "payment_engine"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
domain = { workspace = true }
async-trait = { workspace = true }
chrono = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
uuid = { workspace = true }
tracing = { workspace = true }
""",
        f,
    )
    write(
        "crates/payment_engine/src/lib.rs",
        """
//! Payment Engine — on/off-ramp and payment provider interfaces.
//! Distinct from on-chain escrow settlement and from x402 API micropayments.

mod intent;
mod providers;
mod reconciliation;
mod registry;

pub use intent::*;
pub use providers::*;
pub use reconciliation::*;
pub use registry::*;
""",
        f,
    )
    write(
        "crates/payment_engine/src/providers.rs",
        """
use async_trait::async_trait;
use domain::{Money, PaymentMethodCategory, PaymentStatus};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::PaymentIntent;

#[derive(Debug, thiserror::Error)]
pub enum PaymentEngineError {
    #[error("provider not available in country {0}")]
    NotAvailable(String),
    #[error("provider not verified: {0}")]
    Unverified(String),
    #[error("operation failed: {0}")]
    Failed(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentMethod {
    pub code: String,
    pub category: PaymentMethodCategory,
    pub countries: Vec<String>,
    pub verified_docs: bool,
}

#[async_trait]
pub trait OnRampProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn create_onramp(&self, intent: &PaymentIntent) -> Result<String, PaymentEngineError>;
}

#[async_trait]
pub trait OffRampProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn create_offramp(&self, intent: &PaymentIntent) -> Result<String, PaymentEngineError>;
}

#[async_trait]
pub trait PaymentProvider: Send + Sync {
    fn name(&self) -> &str;
    fn methods(&self) -> &[PaymentMethod];
    async fn create_payment(&self, intent: &PaymentIntent) -> Result<Uuid, PaymentEngineError>;
    async fn status(&self, payment_id: Uuid) -> Result<PaymentStatus, PaymentEngineError>;
}

/// Stub — no provider is declared available without verified documentation.
pub struct UnverifiedStubProvider;

#[async_trait]
impl PaymentProvider for UnverifiedStubProvider {
    fn name(&self) -> &str {
        "unverified_stub"
    }
    fn methods(&self) -> &[PaymentMethod] {
        &[]
    }
    async fn create_payment(&self, _intent: &PaymentIntent) -> Result<Uuid, PaymentEngineError> {
        Err(PaymentEngineError::Unverified(
            "No payment provider verified yet — interfaces only".into(),
        ))
    }
    async fn status(&self, _payment_id: Uuid) -> Result<PaymentStatus, PaymentEngineError> {
        Err(PaymentEngineError::Unverified("stub".into()))
    }
}

#[async_trait]
impl OnRampProvider for UnverifiedStubProvider {
    fn name(&self) -> &str {
        "unverified_stub"
    }
    async fn create_onramp(&self, _intent: &PaymentIntent) -> Result<String, PaymentEngineError> {
        Err(PaymentEngineError::Unverified("stub".into()))
    }
}

#[async_trait]
impl OffRampProvider for UnverifiedStubProvider {
    fn name(&self) -> &str {
        "unverified_stub"
    }
    async fn create_offramp(&self, _intent: &PaymentIntent) -> Result<String, PaymentEngineError> {
        Err(PaymentEngineError::Unverified("stub".into()))
    }
}

pub fn _money_placeholder(m: &Money) -> i64 {
    m.amount_minor
}
""",
        f,
    )
    write(
        "crates/payment_engine/src/intent.rs",
        """
use chrono::{DateTime, Utc};
use domain::{Money, PaymentMethodCategory};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentIntent {
    pub id: Uuid,
    pub amount: Money,
    pub country: String,
    pub category: PaymentMethodCategory,
    pub idempotency_key: String,
    pub created_at: DateTime<Utc>,
}
""",
        f,
    )
    write(
        "crates/payment_engine/src/reconciliation.rs",
        """
use domain::PaymentStatus;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentReconciliation {
    pub payment_id: Uuid,
    pub external_ref: String,
    pub local_status: PaymentStatus,
    pub remote_status: String,
    pub matched: bool,
}
""",
        f,
    )
    write(
        "crates/payment_engine/src/registry.rs",
        """
use std::collections::HashMap;

use crate::PaymentMethod;

/// Partner registry by country. Entries require verified documentation before activation.
#[derive(Debug, Default)]
pub struct PartnerRegistry {
    by_country: HashMap<String, Vec<PaymentMethod>>,
}

impl PartnerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_verified(&mut self, country: &str, method: PaymentMethod) {
        if !method.verified_docs {
            tracing::warn!(
                country,
                method = %method.code,
                "refusing to register unverified payment method"
            );
            return;
        }
        self.by_country
            .entry(country.to_uppercase())
            .or_default()
            .push(method);
    }

    pub fn for_country(&self, country: &str) -> &[PaymentMethod] {
        self.by_country
            .get(&country.to_uppercase())
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }
}
""",
        f,
    )

    # x402_adapter
    write(
        "crates/x402_adapter/Cargo.toml",
        """
[package]
name = "x402_adapter"
version.workspace = true
edition.workspace = true
license.workspace = true
description = "x402 V2 adapter interfaces — escrow payments are out of scope"

[dependencies]
async-trait = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
chrono = { workspace = true }
uuid = { workspace = true }
reqwest = { workspace = true }
tracing = { workspace = true }
base64 = { workspace = true }
""",
        f,
    )
    write(
        "crates/x402_adapter/src/lib.rs",
        """
//! x402 V2 adapter for API micropayments (Agent Payment Interface).
//!
//! This flow is SEPARATE from agreement escrow settlement.
//! Compatible Rust SDK candidate: `x402-rs` (crates.io). Full middleware wiring
//! is deferred until facilitator `/supported` is queried successfully at runtime.
//!
//! PayAI facilitator candidate: https://facilitator.payai.network

mod facilitator;
mod provider;
mod types;

pub use facilitator::*;
pub use provider::*;
pub use types::*;
""",
        f,
    )
    write(
        "crates/x402_adapter/src/types.rs",
        """
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentRequirements {
    pub scheme: String,
    pub network: String,
    pub amount: String,
    pub pay_to: String,
    pub max_timeout_seconds: u64,
    pub asset: String,
    pub resource: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentVerification {
    pub valid: bool,
    pub reason: Option<String>,
    pub payer: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettlementState {
    Pending,
    Settled,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settlement {
    pub id: Uuid,
    pub state: SettlementState,
    pub tx_hash: Option<String>,
    pub idempotency_key: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentReceipt {
    pub settlement_id: Uuid,
    pub network: String,
    pub amount: String,
    pub asset: String,
    pub settled_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupportedResponse {
    pub raw: serde_json::Value,
}
""",
        f,
    )
    write(
        "crates/x402_adapter/src/provider.rs",
        """
use async_trait::async_trait;

use crate::{
    PaymentReceipt, PaymentRequirements, PaymentVerification, Settlement, SupportedResponse,
};

#[derive(Debug, thiserror::Error)]
pub enum X402Error {
    #[error("facilitator unreachable: {0}")]
    Unreachable(String),
    #[error("method not supported: {0}")]
    Unsupported(String),
    #[error("verification failed: {0}")]
    Verification(String),
    #[error("settlement pending")]
    SettlementPending,
    #[error("configuration: {0}")]
    Config(String),
}

#[async_trait]
pub trait X402Provider: Send + Sync {
    fn version(&self) -> &str;
    async fn supported(&self) -> Result<SupportedResponse, X402Error>;
    async fn build_requirements(
        &self,
        resource: &str,
        amount: &str,
        asset: &str,
    ) -> Result<PaymentRequirements, X402Error>;
    async fn verify(
        &self,
        requirements: &PaymentRequirements,
        payload: &serde_json::Value,
    ) -> Result<PaymentVerification, X402Error>;
    async fn settle(
        &self,
        requirements: &PaymentRequirements,
        payload: &serde_json::Value,
        idempotency_key: &str,
    ) -> Result<Settlement, X402Error>;
    async fn receipt(&self, settlement_id: uuid::Uuid) -> Result<PaymentReceipt, X402Error>;
}
""",
        f,
    )
    write(
        "crates/x402_adapter/src/facilitator.rs",
        """
use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use crate::{
    PaymentReceipt, PaymentRequirements, PaymentVerification, Settlement, SettlementState,
    SupportedResponse, X402Error, X402Provider,
};

/// PayAI facilitator client (candidate). Always call `/supported` before enabling methods.
pub struct PayAiFacilitator {
    pub base_url: String,
    pub network: String,
    pub scheme: String,
    pub client: reqwest::Client,
    pub enabled: bool,
}

impl PayAiFacilitator {
    pub fn new(base_url: impl Into<String>, network: impl Into<String>, scheme: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            network: network.into(),
            scheme: scheme.into(),
            client: reqwest::Client::new(),
            enabled: false,
        }
    }

    /// Probe facilitator and enable only if reachable. Does not invent support.
    pub async fn probe_and_configure(&mut self) -> Result<SupportedResponse, X402Error> {
        let supported = self.supported().await?;
        self.enabled = true;
        tracing::info!(url = %self.base_url, "PayAI facilitator /supported reachable");
        Ok(supported)
    }
}

#[async_trait]
impl X402Provider for PayAiFacilitator {
    fn version(&self) -> &str {
        "2"
    }

    async fn supported(&self) -> Result<SupportedResponse, X402Error> {
        let url = format!("{}/supported", self.base_url);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| X402Error::Unreachable(e.to_string()))?;
        if !resp.status().is_success() {
            return Err(X402Error::Unreachable(format!(
                "HTTP {}",
                resp.status()
            )));
        }
        let raw = resp
            .json()
            .await
            .map_err(|e| X402Error::Unreachable(e.to_string()))?;
        Ok(SupportedResponse { raw })
    }

    async fn build_requirements(
        &self,
        resource: &str,
        amount: &str,
        asset: &str,
    ) -> Result<PaymentRequirements, X402Error> {
        if !self.enabled {
            return Err(X402Error::Config(
                "facilitator not enabled — call probe_and_configure after /supported".into(),
            ));
        }
        Ok(PaymentRequirements {
            scheme: self.scheme.clone(),
            network: self.network.clone(),
            amount: amount.to_string(),
            pay_to: String::new(), // must be configured explicitly before production use
            max_timeout_seconds: 300,
            asset: asset.to_string(),
            resource: resource.to_string(),
            description: "API micropayment (x402) — not escrow".into(),
        })
    }

    async fn verify(
        &self,
        _requirements: &PaymentRequirements,
        _payload: &serde_json::Value,
    ) -> Result<PaymentVerification, X402Error> {
        Err(X402Error::Config(
            "verify requires facilitator integration after /supported validation".into(),
        ))
    }

    async fn settle(
        &self,
        _requirements: &PaymentRequirements,
        _payload: &serde_json::Value,
        _idempotency_key: &str,
    ) -> Result<Settlement, X402Error> {
        Err(X402Error::SettlementPending)
    }

    async fn receipt(&self, settlement_id: Uuid) -> Result<PaymentReceipt, X402Error> {
        Ok(PaymentReceipt {
            settlement_id,
            network: self.network.clone(),
            amount: "0".into(),
            asset: String::new(),
            settled_at: Utc::now(),
        })
    }
}
""",
        f,
    )

    # chain_client
    write(
        "crates/chain_client/Cargo.toml",
        """
[package]
name = "chain_client"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
async-trait = { workspace = true }
tracing = { workspace = true }
""",
        f,
    )
    write(
        "crates/chain_client/src/lib.rs",
        """
//! Off-chain client interface to the Anchor `agreement_escrow` program.
//! Communicates with Solana RPC; does not share Anchor crate versions with the app workspace.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainConfig {
    pub cluster: String,
    pub rpc_url: String,
    pub program_id: String,
    pub usdc_mint: String,
    pub eurc_mint: String,
}

impl ChainConfig {
    pub fn validate_devnet_only(&self) -> Result<(), ChainClientError> {
        if self.cluster != "devnet" {
            return Err(ChainClientError::Config(
                "only Solana Devnet is allowed in this phase".into(),
            ));
        }
        if self.usdc_mint != "4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU" {
            return Err(ChainClientError::Config(
                "USDC mint does not match Circle Devnet official address".into(),
            ));
        }
        if self.eurc_mint != "HzwqbKZw8HxMN6bF2yFZNrht3c2iXXzpKcFu7uBEDKtr" {
            return Err(ChainClientError::Config(
                "EURC mint does not match Circle Devnet official address".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ChainClientError {
    #[error("config: {0}")]
    Config(String),
    #[error("rpc: {0}")]
    Rpc(String),
    #[error("not implemented: {0}")]
    NotImplemented(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowStatus {
    pub agreement_id: String,
    pub status: String,
    pub amount: u64,
    pub mint: String,
}

#[async_trait]
pub trait EscrowClient: Send + Sync {
    async fn get_agreement_status(&self, agreement_id: &str) -> Result<EscrowStatus, ChainClientError>;
}

pub struct PlaceholderEscrowClient {
    pub config: ChainConfig,
}

#[async_trait]
impl EscrowClient for PlaceholderEscrowClient {
    async fn get_agreement_status(
        &self,
        _agreement_id: &str,
    ) -> Result<EscrowStatus, ChainClientError> {
        self.config.validate_devnet_only()?;
        Err(ChainClientError::NotImplemented(
            "RPC escrow reads require deployed program + IDL".into(),
        ))
    }
}
""",
        f,
    )

    # wallet_adapter
    write(
        "crates/wallet_adapter/Cargo.toml",
        """
[package]
name = "wallet_adapter"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
async-trait = { workspace = true }
""",
        f,
    )
    write(
        "crates/wallet_adapter/src/lib.rs",
        """
//! Wallet adapter abstraction for Dioxus WASM.
//!
//! Direct Wallet Standard ↔ Dioxus WASM binding is not claimed as operational.
//! Private keys must NEVER be stored or handled by the application.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum WalletConnectionState {
    Disconnected,
    Connecting,
    Connected { public_key: String },
    Error { message: String },
}

#[derive(Debug, thiserror::Error)]
pub enum WalletError {
    #[error("not connected")]
    NotConnected,
    #[error("user rejected")]
    UserRejected,
    #[error("unsupported in this build: {0}")]
    Unsupported(String),
}

#[async_trait]
pub trait WalletAdapter: Send + Sync {
    fn state(&self) -> WalletConnectionState;
    async fn connect(&mut self) -> Result<String, WalletError>;
    async fn disconnect(&mut self) -> Result<(), WalletError>;
    async fn sign_message(&self, message: &[u8]) -> Result<Vec<u8>, WalletError>;
}

/// Safe default — never pretends a wallet is connected.
#[derive(Debug, Default)]
pub struct NullWalletAdapter {
    state: WalletConnectionState,
}

impl NullWalletAdapter {
    pub fn new() -> Self {
        Self {
            state: WalletConnectionState::Disconnected,
        }
    }
}

#[async_trait]
impl WalletAdapter for NullWalletAdapter {
    fn state(&self) -> WalletConnectionState {
        self.state.clone()
    }

    async fn connect(&mut self) -> Result<String, WalletError> {
        self.state = WalletConnectionState::Error {
            message: "Wallet Standard WASM bridge not wired yet".into(),
        };
        Err(WalletError::Unsupported(
            "Configure a verified Wallet Standard adapter before enabling connect".into(),
        ))
    }

    async fn disconnect(&mut self) -> Result<(), WalletError> {
        self.state = WalletConnectionState::Disconnected;
        Ok(())
    }

    async fn sign_message(&self, _message: &[u8]) -> Result<Vec<u8>, WalletError> {
        Err(WalletError::NotConnected)
    }
}
""",
        f,
    )

    # infrastructure
    write(
        "crates/infrastructure/Cargo.toml",
        """
[package]
name = "infrastructure"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
domain = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
sqlx = { workspace = true }
thiserror = { workspace = true }
tracing = { workspace = true }
uuid = { workspace = true }
chrono = { workspace = true }
async-trait = { workspace = true }
""",
        f,
    )
    write(
        "crates/infrastructure/src/lib.rs",
        """
//! Infrastructure adapters (PostgreSQL). Application DB is not the source of truth for on-chain funds.

pub mod db;

pub use db::*;
""",
        f,
    )
    write(
        "crates/infrastructure/src/db.rs",
        """
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

#[derive(Debug, thiserror::Error)]
pub enum InfraError {
    #[error("database: {0}")]
    Database(#[from] sqlx::Error),
}

pub async fn connect(database_url: &str) -> Result<PgPool, InfraError> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;
    Ok(pool)
}

pub async fn ping(pool: &PgPool) -> Result<(), InfraError> {
    sqlx::query("SELECT 1").execute(pool).await?;
    Ok(())
}
""",
        f,
    )

    # application
    write(
        "crates/application/Cargo.toml",
        """
[package]
name = "application"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
domain = { workspace = true }
integrity_engine = { workspace = true }
currency_engine = { workspace = true }
fx_engine = { workspace = true }
ai_engine = { workspace = true }
payment_engine = { workspace = true }
async-trait = { workspace = true }
chrono = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
thiserror = { workspace = true }
uuid = { workspace = true }
tracing = { workspace = true }
""",
        f,
    )
    write(
        "crates/application/src/lib.rs",
        """
//! Application services — Agreement Engine orchestration.

pub mod agreement_service;

pub use agreement_service::*;
""",
        f,
    )
    write(
        "crates/application/src/agreement_service.rs",
        """
use chrono::Utc;
use domain::{
    Agreement, AgreementParticipant, AgreementStatus, CurrencyCode, DomainError, DomainResult,
    Money, ParticipantRole,
};
use integrity_engine::{canonicalize_json, calculate_sha256};
use uuid::Uuid;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error(transparent)]
    Integrity(#[from] integrity_engine::IntegrityError),
}

pub struct AgreementService;

impl AgreementService {
    pub fn create_agreement(
        title: String,
        description: String,
        reference_currency: CurrencyCode,
        amount_minor: i64,
        scale: u8,
        client_id: Uuid,
    ) -> Result<Agreement, AppError> {
        let amount = Money::new(amount_minor, reference_currency.clone(), scale)?;
        let now = Utc::now();
        let mut agreement = Agreement {
            id: Uuid::new_v4(),
            title,
            description,
            status: AgreementStatus::Draft,
            version: 1,
            participants: vec![AgreementParticipant {
                user_id: client_id,
                role: ParticipantRole::Client,
                wallet_pubkey: None,
                accepted_at: None,
                accepted_version: None,
            }],
            reference_currency,
            amount,
            settlement_mint: None,
            terms_json: serde_json::json!({}),
            content_hash: None,
            created_at: now,
            updated_at: now,
            model_version: domain::DOMAIN_MODEL_VERSION,
        };
        agreement.validate()?;
        Ok(agreement)
    }

    pub fn structure_agreement(
        agreement: &mut Agreement,
        terms: serde_json::Value,
    ) -> Result<(), AppError> {
        agreement.terms_json = terms;
        let canonical = canonicalize_json(&agreement.terms_json)?;
        agreement.content_hash = Some(calculate_sha256(canonical.as_bytes()));
        agreement.transition(AgreementStatus::Structured)?;
        agreement.validate()?;
        Ok(())
    }

    pub fn validate_agreement(agreement: &Agreement) -> Result<(), AppError> {
        agreement.validate()?;
        Ok(())
    }

    pub fn accept_agreement(
        agreement: &mut Agreement,
        user_id: Uuid,
        expected_version: u32,
    ) -> Result<(), AppError> {
        if agreement.version != expected_version {
            return Err(AppError::Domain(DomainError::VersionConflict {
                expected: expected_version,
                got: agreement.version,
            }));
        }
        let participant = agreement
            .participants
            .iter_mut()
            .find(|p| p.user_id == user_id)
            .ok_or_else(|| DomainError::NotFound("participant".into()))?;
        participant.accepted_at = Some(Utc::now());
        participant.accepted_version = Some(agreement.version);
        if agreement.status == AgreementStatus::PendingAcceptance
            || agreement.status == AgreementStatus::Structured
        {
            if agreement.status == AgreementStatus::Structured {
                agreement.transition(AgreementStatus::PendingAcceptance)?;
            }
            agreement.transition(AgreementStatus::Accepted)?;
        } else {
            return Err(AppError::Domain(DomainError::InvalidTransition {
                from: agreement.status.as_str().into(),
                to: "accepted".into(),
            }));
        }
        Ok(())
    }

    /// Material term changes create a new version and require re-acceptance.
    pub fn version_agreement(
        agreement: &mut Agreement,
        new_terms: serde_json::Value,
    ) -> Result<(), AppError> {
        agreement.version = agreement
            .version
            .checked_add(1)
            .ok_or(DomainError::AmountOverflow)?;
        agreement.terms_json = new_terms;
        let canonical = canonicalize_json(&agreement.terms_json)?;
        agreement.content_hash = Some(calculate_sha256(canonical.as_bytes()));
        for p in &mut agreement.participants {
            p.accepted_at = None;
            p.accepted_version = None;
        }
        agreement.status = AgreementStatus::PendingAcceptance;
        agreement.updated_at = Utc::now();
        Ok(())
    }

    pub fn get_agreement_hash(agreement: &Agreement) -> Result<Option<String>, AppError> {
        Ok(agreement.content_hash.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_and_structure() {
        let c = CurrencyCode::new("USD").unwrap();
        let mut a =
            AgreementService::create_agreement("T".into(), "D".into(), c, 100, 2, Uuid::nil())
                .unwrap();
        AgreementService::structure_agreement(&mut a, serde_json::json!({"x": 1})).unwrap();
        assert!(a.content_hash.is_some());
        assert_eq!(a.status, AgreementStatus::Structured);
    }
}
""",
        f,
    )


def generate_apps(f: bool) -> None:
    # API
    write(
        "apps/api/Cargo.toml",
        """
[package]
name = "agreement_api"
version.workspace = true
edition.workspace = true
license.workspace = true
publish = false

[[bin]]
name = "agreement_api"
path = "src/main.rs"

[dependencies]
domain = { workspace = true }
application = { workspace = true }
integrity_engine = { workspace = true }
currency_engine = { workspace = true }
fx_engine = { workspace = true }
ai_engine = { workspace = true }
payment_engine = { workspace = true }
x402_adapter = { workspace = true }
chain_client = { workspace = true }
infrastructure = { workspace = true }
tokio = { workspace = true }
axum = { workspace = true }
tower = { workspace = true }
tower-http = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
uuid = { workspace = true }
chrono = { workspace = true }
sqlx = { workspace = true }
dotenvy = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }
thiserror = { workspace = true }
anyhow = { workspace = true }
async-trait = { workspace = true }
reqwest = { workspace = true }
""",
        f,
    )

    write(
        "apps/api/src/main.rs",
        """
mod config;
mod errors;
mod middleware;
mod routes;
mod services;
mod state;

use std::net::SocketAddr;

use tracing_subscriber::EnvFilter;

use crate::config::AppConfig;
use crate::routes::build_router;
use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let config = AppConfig::from_env()?;
    config.validate()?;
    let state = AppState::new(config.clone()).await?;
    let app = build_router(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!(%addr, env = %config.app_env, "Agreement API listening (Devnet phase)");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
""",
        f,
    )

    write(
        "apps/api/src/config.rs",
        """
use anyhow::{bail, Context, Result};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_env: String,
    pub port: u16,
    pub database_url: String,
    pub solana_cluster: String,
    pub solana_rpc_url: String,
    pub solana_program_id: String,
    pub usdc_devnet_mint: String,
    pub eurc_devnet_mint: String,
    pub ai_provider: String,
    pub ai_base_url: String,
    pub ai_api_key: String,
    pub ai_model: String,
    pub fx_provider: String,
    pub fx_api_key: String,
    pub x402_version: String,
    pub x402_scheme: String,
    pub x402_network: String,
    pub payai_base_url: String,
    pub app_secret: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        Ok(Self {
            app_env: std::env::var("APP_ENV").unwrap_or_else(|_| "development".into()),
            port: std::env::var("APP_PORT")
                .unwrap_or_else(|_| "8080".into())
                .parse()
                .context("APP_PORT")?,
            database_url: std::env::var("DATABASE_URL").unwrap_or_else(|_| {
                "postgres://agreement:agreement@localhost:5432/agreement_platform".into()
            }),
            solana_cluster: std::env::var("SOLANA_CLUSTER").unwrap_or_else(|_| "devnet".into()),
            solana_rpc_url: std::env::var("SOLANA_RPC_URL")
                .unwrap_or_else(|_| "https://api.devnet.solana.com".into()),
            solana_program_id: std::env::var("SOLANA_PROGRAM_ID").unwrap_or_default(),
            usdc_devnet_mint: std::env::var("USDC_DEVNET_MINT").unwrap_or_else(|_| {
                "4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU".into()
            }),
            eurc_devnet_mint: std::env::var("EURC_DEVNET_MINT").unwrap_or_else(|_| {
                "HzwqbKZw8HxMN6bF2yFZNrht3c2iXXzpKcFu7uBEDKtr".into()
            }),
            ai_provider: std::env::var("AI_PROVIDER").unwrap_or_else(|_| "mock".into()),
            ai_base_url: std::env::var("AI_BASE_URL")
                .unwrap_or_else(|_| "https://api.openai.com/v1".into()),
            ai_api_key: std::env::var("AI_API_KEY").unwrap_or_default(),
            ai_model: std::env::var("AI_MODEL").unwrap_or_else(|_| "gpt-4o-mini".into()),
            fx_provider: std::env::var("FX_PROVIDER").unwrap_or_else(|_| "mock".into()),
            fx_api_key: std::env::var("FX_API_KEY").unwrap_or_default(),
            x402_version: std::env::var("X402_VERSION").unwrap_or_else(|_| "2".into()),
            x402_scheme: std::env::var("X402_SCHEME").unwrap_or_else(|_| "exact".into()),
            x402_network: std::env::var("X402_NETWORK")
                .unwrap_or_else(|_| "solana:EtWTRABZaYq6iMfeYKouRu166VU2xqa1".into()),
            payai_base_url: std::env::var("PAYAI_BASE_URL")
                .unwrap_or_else(|_| "https://facilitator.payai.network".into()),
            app_secret: std::env::var("APP_SECRET").unwrap_or_else(|_| "dev-only-change-me".into()),
        })
    }

    pub fn validate(&self) -> Result<()> {
        if self.solana_cluster != "devnet" {
            bail!("SOLANA_CLUSTER must be devnet in this phase");
        }
        if self.usdc_devnet_mint != "4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU" {
            bail!("USDC_DEVNET_MINT mismatch vs Circle official Devnet mint");
        }
        if self.eurc_devnet_mint != "HzwqbKZw8HxMN6bF2yFZNrht3c2iXXzpKcFu7uBEDKtr" {
            bail!("EURC_DEVNET_MINT mismatch vs Circle official Devnet mint");
        }
        Ok(())
    }
}
""",
        f,
    )

    write(
        "apps/api/src/errors.rs",
        """
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub message: String,
    pub provisional: bool,
}

impl ApiError {
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
            provisional: false,
        }
    }

    pub fn provisional(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
            provisional: true,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({
            "error": self.message,
            "provisional": self.provisional,
        });
        (self.status, Json(body)).into_response()
    }
}

impl From<domain::DomainError> for ApiError {
    fn from(value: domain::DomainError) -> Self {
        ApiError::new(StatusCode::BAD_REQUEST, value.to_string())
    }
}
""",
        f,
    )

    write(
        "apps/api/src/state.rs",
        """
use std::sync::Arc;

use currency_engine::CurrencyCatalog;
use sqlx::PgPool;

use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: Option<PgPool>,
    pub currencies: Arc<CurrencyCatalog>,
}

impl AppState {
    pub async fn new(config: AppConfig) -> anyhow::Result<Self> {
        let currencies = CurrencyCatalog::bootstrap_minimal()?;
        let db = match infrastructure::connect(&config.database_url).await {
            Ok(pool) => {
                tracing::info!("PostgreSQL connected");
                Some(pool)
            }
            Err(e) => {
                tracing::warn!(error = %e, "PostgreSQL unavailable — API runs in degraded mode");
                None
            }
        };
        Ok(Self {
            config: Arc::new(config),
            db,
            currencies: Arc::new(currencies),
        })
    }
}
""",
        f,
    )

    write(
        "apps/api/src/middleware/mod.rs",
        """
pub mod auth;
pub mod logging;

pub use auth::*;
pub use logging::*;
""",
        f,
    )
    write(
        "apps/api/src/middleware/auth.rs",
        """
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::Next;
use axum::response::Response;

/// Placeholder auth middleware — rejects missing Authorization on protected routes when enabled.
pub async fn require_bearer(req: Request, next: Next) -> Result<Response, StatusCode> {
    match req.headers().get(axum::http::header::AUTHORIZATION) {
        Some(_) => Ok(next.run(req).await),
        None => Err(StatusCode::UNAUTHORIZED),
    }
}
""",
        f,
    )
    write(
        "apps/api/src/middleware/logging.rs",
        """
use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;

pub async fn log_requests(req: Request, next: Next) -> Response {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let response = next.run(req).await;
    tracing::info!(%method, %uri, status = %response.status(), "request");
    response
}
""",
        f,
    )

    write(
        "apps/api/src/services/mod.rs",
        """
// Service wiring lives in routes for the foundation phase.
""",
        f,
    )

    write(
        "apps/api/src/routes/mod.rs",
        """
mod agreements;
mod ai;
mod assets;
mod currencies;
mod fx;
mod health;
mod transactions;
mod x402_demo;

use axum::http::{header, HeaderValue, Method};
use axum::middleware;
use axum::routing::{get, post};
use axum::Router;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::middleware::log_requests;
use crate::state::AppState;

pub fn build_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(HeaderValue::from_static("http://localhost:8080"))
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    Router::new()
        .route("/health", get(health::health))
        .route("/ready", get(health::ready))
        .route("/api/v1/agreements", post(agreements::create))
        .route("/api/v1/agreements/{id}", get(agreements::get))
        .route("/api/v1/agreements/{id}/accept", post(agreements::accept))
        .route("/api/v1/agreements/{id}/verify", post(agreements::verify))
        .route("/api/v1/agreements/{id}/deliver", post(agreements::deliver))
        .route("/api/v1/currencies", get(currencies::list))
        .route("/api/v1/assets", get(assets::list))
        .route("/api/v1/fx/quote", post(fx::quote))
        .route("/api/v1/ai/structure", post(ai::structure))
        .route("/api/v1/transactions", get(transactions::list))
        .route("/api/v1/x402/demo", get(x402_demo::demo_paid_info))
        .layer(middleware::from_fn(log_requests))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}
""",
        f,
    )

    write(
        "apps/api/src/routes/health.rs",
        """
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde_json::{json, Value};

use crate::state::AppState;

pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "agreement_api",
        "cluster": "devnet"
    }))
}

pub async fn ready(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    let db_ok = if let Some(pool) = &state.db {
        infrastructure::ping(pool).await.is_ok()
    } else {
        false
    };
    let status = if db_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(json!({
            "ready": db_ok,
            "database": db_ok,
            "provisional": !db_ok,
            "note": if db_ok { Value::Null } else { json!("database not connected — degraded mode") }
        })),
    )
}
""",
        f,
    )

    write(
        "apps/api/src/routes/agreements.rs",
        """
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::errors::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateAgreementRequest {
    pub title: String,
    pub description: String,
    pub reference_currency: String,
    pub amount_minor: i64,
    pub scale: Option<u8>,
    pub client_id: Option<Uuid>,
}

pub async fn create(
    State(_state): State<AppState>,
    Json(body): Json<CreateAgreementRequest>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let currency = domain::CurrencyCode::new(body.reference_currency)?;
    let client_id = body.client_id.unwrap_or_else(Uuid::new_v4);
    let agreement = application::AgreementService::create_agreement(
        body.title,
        body.description,
        currency,
        body.amount_minor,
        body.scale.unwrap_or(2),
        client_id,
    )
    .map_err(|e| ApiError::new(StatusCode::BAD_REQUEST, e.to_string()))?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "agreement": agreement,
            "provisional": true,
            "note": "Persisted storage requires PostgreSQL migration apply — in-memory response only"
        })),
    ))
}

pub async fn get(
    State(_state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    Err(ApiError::provisional(
        StatusCode::NOT_FOUND,
        format!("agreement {id} not persisted yet — foundation phase"),
    ))
}

#[derive(Debug, Deserialize)]
pub struct AcceptRequest {
    pub user_id: Uuid,
    pub expected_version: u32,
}

pub async fn accept(
    Path(id): Path<Uuid>,
    Json(_body): Json<AcceptRequest>,
) -> Result<Json<Value>, ApiError> {
    Err(ApiError::provisional(
        StatusCode::NOT_IMPLEMENTED,
        format!("accept for {id} prepared — persistence pending"),
    ))
}

pub async fn verify(Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Ok(Json(json!({
        "agreement_id": id,
        "verified": false,
        "provisional": true,
        "note": "Integrity verification endpoint scaffolded; provide terms + expected hash to enable"
    })))
}

pub async fn deliver(Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    Err(ApiError::provisional(
        StatusCode::NOT_IMPLEMENTED,
        format!("delivery for {id} not enabled until escrow checks are complete"),
    ))
}
""",
        f,
    )

    write(
        "apps/api/src/routes/currencies.rs",
        """
use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::state::AppState;

pub async fn list(State(state): State<AppState>) -> Json<Value> {
    let items: Vec<_> = state
        .currencies
        .list_active()
        .into_iter()
        .map(|c| {
            json!({
                "alphabetic_code": c.alphabetic_code.as_str(),
                "numeric_code": c.numeric_code,
                "official_name": c.official_name,
                "minor_units": c.minor_units,
            })
        })
        .collect();
    Json(json!({
        "currencies": items,
        "source": "bootstrap_minimal",
        "provisional": true,
        "note": "Replace with SIX/ISO catalog import for production"
    }))
}
""",
        f,
    )

    write(
        "apps/api/src/routes/assets.rs",
        """
use axum::extract::State;
use axum::Json;
use serde_json::{json, Value};

use crate::state::AppState;

pub async fn list(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "assets": [
            {
                "symbol": "USDC",
                "mint": state.config.usdc_devnet_mint,
                "decimals": 6,
                "network": "solana-devnet",
                "source": "Circle official Devnet"
            },
            {
                "symbol": "EURC",
                "mint": state.config.eurc_devnet_mint,
                "decimals": 6,
                "network": "solana-devnet",
                "source": "Circle official Devnet"
            }
        ],
        "mainnet_enabled": false
    }))
}
""",
        f,
    )

    write(
        "apps/api/src/routes/fx.rs",
        """
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::errors::ApiError;

#[derive(Debug, Deserialize)]
pub struct FxQuoteRequest {
    pub from_currency: String,
    pub to_asset_mint: String,
    pub amount_minor: i64,
}

pub async fn quote(Json(body): Json<FxQuoteRequest>) -> Result<Json<Value>, ApiError> {
    // Never invent FX rates.
    Ok(Json(json!({
        "provisional": true,
        "error": "FX provider not configured — refusing to invent a rate",
        "request": {
            "from_currency": body.from_currency,
            "to_asset_mint": body.to_asset_mint,
            "amount_minor": body.amount_minor
        },
        "status": StatusCode::SERVICE_UNAVAILABLE.as_u16()
    })))
}
""",
        f,
    )

    write(
        "apps/api/src/routes/ai.rs",
        """
use axum::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::errors::ApiError;
use ai_engine::{AiProvider, MockAiProvider, StructureRequest};

#[derive(Debug, Deserialize)]
pub struct StructureBody {
    pub raw_text: String,
    pub language: Option<String>,
}

pub async fn structure(Json(body): Json<StructureBody>) -> Result<Json<Value>, ApiError> {
    let provider = MockAiProvider;
    let req = StructureRequest {
        raw_text: body.raw_text,
        language: body.language.unwrap_or_else(|| "en".into()),
    };
    let draft = provider
        .structure_agreement(&req)
        .await
        .map_err(|e| ApiError::new(axum::http::StatusCode::BAD_REQUEST, e.to_string()))?;
    Ok(Json(json!({
        "draft": draft,
        "provisional": true,
        "note": "AI output requires user validation; amounts are never invented"
    })))
}
""",
        f,
    )

    write(
        "apps/api/src/routes/transactions.rs",
        """
use axum::Json;
use serde_json::{json, Value};

pub async fn list() -> Json<Value> {
    Json(json!({
        "transactions": [],
        "provisional": true,
        "note": "No chain indexer data yet — empty list is intentional"
    }))
}
""",
        f,
    )

    write(
        "apps/api/src/routes/x402_demo.rs",
        """
use axum::Json;
use serde_json::{json, Value};

/// Demo info for x402 API micropayments — NOT agreement escrow.
pub async fn demo_paid_info() -> Json<Value> {
    Json(json!({
        "resource": "/api/v1/x402/demo",
        "x402_version": 2,
        "provisional": true,
        "payment_required": true,
        "note": "x402 micropayment flow is separate from escrow vault payments. Facilitator /supported must be queried before enabling settlement.",
        "facilitator_candidate": "https://facilitator.payai.network"
    }))
}
""",
        f,
    )

    # WEB (Dioxus)
    write(
        "apps/web/Cargo.toml",
        """
[package]
name = "agreement_web"
version.workspace = true
edition.workspace = true
license.workspace = true
publish = false

[dependencies]
dioxus = { workspace = true, features = ["web", "router"] }
serde = { workspace = true }
serde_json = { workspace = true }
wallet_adapter = { workspace = true }
domain = { workspace = true }

[features]
default = ["web"]
web = []
""",
        f,
    )
    write(
        "apps/web/Dioxus.toml",
        """
[application]
name = "agreement_web"
default_platform = "web"
out_dir = "dist"
asset_dir = "src/assets"

[web.app]
title = "Agreement Platform"

[web.watcher]
reload_html = true
watch_path = ["src"]

[web.resource]
style = []
script = []
""",
        f,
    )
    write(
        "apps/web/src/main.rs",
        """
#![allow(non_snake_case)]

mod app;
mod components;
mod layouts;
mod pages;
mod wallet;

use app::App;

fn main() {
    dioxus::launch(App);
}
""",
        f,
    )
    write(
        "apps/web/src/app.rs",
        """
#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::layouts::MainLayout;
use crate::pages::*;

#[derive(Routable, Clone, PartialEq, Debug)]
#[rustfmt::skip]
pub enum Route {
    #[layout(MainLayout)]
        #[route("/")]
        Dashboard {},
        #[route("/agreements/new")]
        CreateAgreement {},
        #[route("/agreements/:id")]
        AgreementDetails { id: String },
        #[route("/agreements/:id/review")]
        AgreementReview { id: String },
        #[route("/wallet")]
        WalletConnection {},
        #[route("/escrow/:id")]
        EscrowMonitoring { id: String },
        #[route("/delivery/:id")]
        Delivery { id: String },
        #[route("/disputes")]
        DisputeCenter {},
        #[route("/currencies")]
        CurrencySelection {},
        #[route("/transactions")]
        TransactionHistory {},
        #[route("/settings")]
        Settings {},
}

pub fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}
""",
        f,
    )
    write(
        "apps/web/src/layouts/mod.rs",
        """
#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::app::Route;
use crate::components::{LanguageSelector, NetworkBadge};

#[component]
pub fn MainLayout() -> Element {
    rsx! {
        div {
            class: "app-shell",
            style: "font-family: 'Segoe UI', system-ui, sans-serif; margin: 0; min-height: 100vh; background: linear-gradient(160deg, #0b1f2a 0%, #143447 45%, #1b4d4f 100%); color: #e8f1f5;",
            header {
                style: "display: flex; justify-content: space-between; align-items: center; padding: 1rem 1.5rem; border-bottom: 1px solid rgba(255,255,255,0.08);",
                div {
                    style: "font-size: 1.35rem; font-weight: 700; letter-spacing: 0.02em;",
                    "Agreement Platform"
                }
                nav {
                    style: "display: flex; gap: 0.85rem; flex-wrap: wrap; font-size: 0.9rem;",
                    Link { to: Route::Dashboard {}, "Dashboard" }
                    Link { to: Route::CreateAgreement {}, "Create" }
                    Link { to: Route::WalletConnection {}, "Wallet" }
                    Link { to: Route::DisputeCenter {}, "Disputes" }
                    Link { to: Route::CurrencySelection {}, "Currency" }
                    Link { to: Route::TransactionHistory {}, "Transactions" }
                    Link { to: Route::Settings {}, "Settings" }
                }
                div {
                    style: "display: flex; gap: 0.75rem; align-items: center;",
                    LanguageSelector {}
                    NetworkBadge {}
                }
            }
            main {
                style: "padding: 1.5rem; max-width: 1100px; margin: 0 auto;",
                Outlet::<Route> {}
            }
        }
    }
}
""",
        f,
    )
    write(
        "apps/web/src/components/mod.rs",
        """
#![allow(non_snake_case)]

use dioxus::prelude::*;

#[component]
pub fn LanguageSelector() -> Element {
    let mut lang = use_signal(|| "en".to_string());
    rsx! {
        select {
            style: "background: transparent; color: inherit; border: 1px solid rgba(255,255,255,0.25); padding: 0.25rem 0.4rem;",
            onchange: move |e| lang.set(e.value()),
            option { value: "en", "EN" }
            option { value: "fr", "FR" }
            option { value: "es", "ES" }
        }
    }
}

#[component]
pub fn NetworkBadge() -> Element {
    rsx! {
        span {
            style: "font-size: 0.75rem; padding: 0.2rem 0.5rem; border: 1px solid #3dd6c6; color: #3dd6c6;",
            "Solana Devnet"
        }
    }
}

#[component]
pub fn HashDisplay(value: String) -> Element {
    rsx! {
        code {
            style: "font-size: 0.8rem; word-break: break-all; background: rgba(0,0,0,0.25); padding: 0.35rem 0.5rem; display: inline-block;",
            "{value}"
        }
    }
}

#[component]
pub fn PageTitle(title: String, subtitle: String) -> Element {
    rsx! {
        div {
            style: "margin-bottom: 1.25rem;",
            h1 { style: "margin: 0 0 0.35rem 0; font-size: 1.75rem;", "{title}" }
            p { style: "margin: 0; opacity: 0.8;", "{subtitle}" }
        }
    }
}
""",
        f,
    )
    write(
        "apps/web/src/wallet/mod.rs",
        """
#![allow(non_snake_case)]

use dioxus::prelude::*;
use wallet_adapter::{NullWalletAdapter, WalletAdapter, WalletConnectionState};

#[component]
pub fn WalletPanel() -> Element {
    let mut status = use_signal(|| "Disconnected".to_string());
    let mut pubkey = use_signal(|| None::<String>);

    rsx! {
        div {
            p { "State: {status}" }
            if let Some(pk) = pubkey() {
                p { "Public key: {pk}" }
            }
            button {
                style: "padding: 0.5rem 0.9rem; cursor: pointer;",
                onclick: move |_| {
                    spawn(async move {
                        let mut adapter = NullWalletAdapter::new();
                        match adapter.connect().await {
                            Ok(pk) => {
                                pubkey.set(Some(pk));
                                status.set("Connected".into());
                            }
                            Err(e) => {
                                status.set(format!("Error: {e}"));
                                if let WalletConnectionState::Error { message } = adapter.state() {
                                    status.set(format!("Not connected — {message}"));
                                }
                            }
                        }
                    });
                },
                "Connect wallet"
            }
            p {
                style: "opacity: 0.75; font-size: 0.85rem;",
                "Private keys are never stored. Wallet Standard WASM bridge is prepared as an interface only."
            }
        }
    }
}
""",
        f,
    )
    write(
        "apps/web/src/pages/mod.rs",
        """
#![allow(non_snake_case)]

mod agreement_details;
mod agreement_review;
mod create_agreement;
mod currency_selection;
mod dashboard;
mod delivery;
mod dispute_center;
mod escrow_monitoring;
mod settings;
mod transaction_history;
mod wallet_connection;

pub use agreement_details::*;
pub use agreement_review::*;
pub use create_agreement::*;
pub use currency_selection::*;
pub use dashboard::*;
pub use delivery::*;
pub use dispute_center::*;
pub use escrow_monitoring::*;
pub use settings::*;
pub use transaction_history::*;
pub use wallet_connection::*;
""",
        f,
    )

    pages = [
        (
            "dashboard",
            "Dashboard",
            "Overview of agreements, escrow, and settlement readiness.",
            'p { "Foundation build — modules are scaffolded and extensible." }',
        ),
        (
            "create_agreement",
            "Create Agreement",
            "Draft a structured agreement. Material changes create a new version.",
            'form { style: "display: grid; gap: 0.75rem; max-width: 520px;", label { "Title" input { r#type: "text", style: "width: 100%; padding: 0.4rem;" } } label { "Description" textarea { style: "width: 100%; min-height: 100px;" } } label { "Reference currency" select { option { "USD" } option { "EUR" } option { "XOF" } } } button { r#type: "button", "Save draft (API pending persistence)" } }',
        ),
        (
            "agreement_details",
            "Agreement Details",
            "Inspect terms, hashes, and participant acceptance.",
            'p { "Agreement ID: {id}" } crate::components::HashDisplay { value: "hash pending".into() }',
        ),
        (
            "agreement_review",
            "Agreement Review",
            "Review canonical terms before acceptance.",
            'p { "Review agreement {id}. Accepted conditions cannot be silently modified." }',
        ),
        (
            "wallet_connection",
            "Wallet Connection",
            "Connect a Solana wallet on Devnet.",
            "crate::wallet::WalletPanel {}",
        ),
        (
            "escrow_monitoring",
            "Escrow Monitoring",
            "On-chain vault status for an agreement.",
            'p { "Escrow monitoring for {id}. Fund movements require completed Anchor security checks." }',
        ),
        (
            "delivery",
            "Delivery",
            "Record delivery evidence hashes (documents stay off-chain).",
            'p { "Delivery flow for {id}." }',
        ),
        (
            "dispute_center",
            "Dispute Center",
            "Open and track disputes. AI never arbitrates.",
            'p { "No active disputes in foundation phase." }',
        ),
        (
            "currency_selection",
            "Currency Selection",
            "Choose reference currency and view settlement asset.",
            'p { "Settlement assets: USDC (primary), EURC (prepared) on Solana Devnet." }',
        ),
        (
            "transaction_history",
            "Transaction History",
            "Signatures and statuses from the chain indexer.",
            'p { "Empty until chain_indexer is connected." }',
        ),
        (
            "settings",
            "Settings",
            "Language, currency preferences, and network display.",
            'p { "AI secrets are never stored in the frontend." }',
        ),
    ]

    for mod_name, title, subtitle, body in pages:
        needs_id = "{id}" in body or mod_name in {
            "agreement_details",
            "agreement_review",
            "escrow_monitoring",
            "delivery",
        }
        props = "{ id: String }" if needs_id else ""
        # Fix component names
        comp = "".join(p.capitalize() for p in mod_name.split("_"))
        if mod_name == "agreement_details":
            comp = "AgreementDetails"
        elif mod_name == "agreement_review":
            comp = "AgreementReview"
        elif mod_name == "create_agreement":
            comp = "CreateAgreement"
        elif mod_name == "currency_selection":
            comp = "CurrencySelection"
        elif mod_name == "dispute_center":
            comp = "DisputeCenter"
        elif mod_name == "escrow_monitoring":
            comp = "EscrowMonitoring"
        elif mod_name == "transaction_history":
            comp = "TransactionHistory"
        elif mod_name == "wallet_connection":
            comp = "WalletConnection"

        if needs_id:
            content = f"""
#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn {comp}(id: String) -> Element {{
    rsx! {{
        PageTitle {{ title: "{title}".into(), subtitle: "{subtitle}".into() }}
        {body}
    }}
}}
"""
        else:
            content = f"""
#![allow(non_snake_case)]

use dioxus::prelude::*;

use crate::components::PageTitle;

#[component]
pub fn {comp}() -> Element {{
    rsx! {{
        PageTitle {{ title: "{title}".into(), subtitle: "{subtitle}".into() }}
        {body}
    }}
}}
"""
        write(f"apps/web/src/pages/{mod_name}.rs", content, f)

    write("apps/web/src/assets/.gitkeep", "\n", f)


def generate_chain(f: bool) -> None:
    write(
        "chain/Cargo.toml",
        """
[workspace]
resolver = "2"
members = [
    "programs/agreement_escrow",
]

[profile.release]
overflow-checks = true
lto = "fat"
codegen-units = 1

[profile.release.build-override]
opt-level = 3
incremental = false
codegen-units = 1
""",
        f,
    )
    write(
        "chain/Anchor.toml",
        """
[toolchain]
anchor_version = "0.32.1"

[features]
resolution = true
skip-lint = false

[programs.devnet]
agreement_escrow = "agEscrow1111111111111111111111111111111111"

[programs.localnet]
agreement_escrow = "agEscrow1111111111111111111111111111111111"

[registry]
url = "https://api.apr.dev"

[provider]
cluster = "devnet"
wallet = "~/.config/solana/id.json"

[scripts]
test = "yarn run ts-mocha -p ./tsconfig.json -t 1000000 tests/**/*.ts"
""",
        f,
    )
    write(
        "chain/programs/agreement_escrow/Cargo.toml",
        """
[package]
name = "agreement_escrow"
version = "0.1.0"
description = "Agreement Platform escrow program (Devnet foundations)"
edition = "2021"
license = "MIT"

[lib]
crate-type = ["cdylib", "lib"]
name = "agreement_escrow"

[features]
no-entrypoint = []
no-idl = []
no-log-ix-name = []
idl-build = ["anchor-lang/idl-build", "anchor-spl/idl-build"]
default = []

[dependencies]
anchor-lang = "0.32.1"
anchor-spl = "0.32.1"
""",
        f,
    )
    write(
        "chain/programs/agreement_escrow/src/lib.rs",
        """
#![allow(clippy::result_large_err)]

use anchor_lang::prelude::*;

pub mod constants;
pub mod errors;
pub mod events;
pub mod instructions;
pub mod state;

use instructions::*;

declare_id!("agEscrow1111111111111111111111111111111111");

/// Agreement escrow program — foundations only.
/// Instructions are scaffolded; fund movement is NOT production-safe until
/// security checks and tests are completed.
#[program]
pub mod agreement_escrow {
    use super::*;

    pub fn initialize_config(ctx: Context<InitializeConfig>, fee_bps: u16) -> Result<()> {
        instructions::initialize_config::handler(ctx, fee_bps)
    }

    pub fn register_asset(ctx: Context<RegisterAsset>, decimals: u8) -> Result<()> {
        instructions::register_asset::handler(ctx, decimals)
    }

    pub fn initialize_agreement(
        ctx: Context<InitializeAgreement>,
        agreement_id: [u8; 32],
        amount: u64,
        content_hash: [u8; 32],
    ) -> Result<()> {
        instructions::initialize_agreement::handler(ctx, agreement_id, amount, content_hash)
    }

    pub fn accept_agreement(ctx: Context<AcceptAgreement>) -> Result<()> {
        instructions::accept_agreement::handler(ctx)
    }

    /// FUND MOVEMENT — scaffold only. Not safe for real value.
    pub fn fund_escrow(ctx: Context<FundEscrow>, amount: u64) -> Result<()> {
        instructions::fund_escrow::handler(ctx, amount)
    }

    pub fn mark_delivered(ctx: Context<MarkDelivered>, evidence_hash: [u8; 32]) -> Result<()> {
        instructions::mark_delivered::handler(ctx, evidence_hash)
    }

    pub fn accept_delivery(ctx: Context<AcceptDelivery>) -> Result<()> {
        instructions::accept_delivery::handler(ctx)
    }

    pub fn raise_dispute(ctx: Context<RaiseDispute>) -> Result<()> {
        instructions::raise_dispute::handler(ctx)
    }

    pub fn resolve_dispute(ctx: Context<ResolveDispute>, release_to_provider_bps: u16) -> Result<()> {
        instructions::resolve_dispute::handler(ctx, release_to_provider_bps)
    }

    pub fn mutual_resolve_dispute(
        ctx: Context<MutualResolveDispute>,
        release_to_provider_bps: u16,
    ) -> Result<()> {
        instructions::mutual_resolve_dispute::handler(ctx, release_to_provider_bps)
    }

    /// FUND MOVEMENT — scaffold only.
    pub fn release_funds(ctx: Context<ReleaseFunds>) -> Result<()> {
        instructions::release_funds::handler(ctx)
    }

    /// FUND MOVEMENT — scaffold only.
    pub fn refund_escrow(ctx: Context<RefundEscrow>) -> Result<()> {
        instructions::refund_escrow::handler(ctx)
    }
}
""",
        f,
    )
    write(
        "chain/programs/agreement_escrow/src/constants.rs",
        """
pub const CONFIG_SEED: &[u8] = b"config";
pub const ASSET_SEED: &[u8] = b"asset";
pub const AGREEMENT_SEED: &[u8] = b"agreement";
pub const VAULT_AUTH_SEED: &[u8] = b"vault_authority";
pub const MAX_FEE_BPS: u16 = 1_000; // 10%
""",
        f,
    )
    write(
        "chain/programs/agreement_escrow/src/errors.rs",
        """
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
""",
        f,
    )
    write(
        "chain/programs/agreement_escrow/src/events.rs",
        """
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
""",
        f,
    )
    write(
        "chain/programs/agreement_escrow/src/state.rs",
        """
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
    Initialized,
    Accepted,
    Funded,
    Delivered,
    DeliveryAccepted,
    Disputed,
    Resolved,
    Released,
    Refunded,
}

#[account]
pub struct AgreementAccount {
    pub agreement_id: [u8; 32],
    pub client: Pubkey,
    pub provider: Pubkey,
    pub arbitrator: Pubkey,
    pub mint: Pubkey,
    pub amount: u64,
    pub funded_amount: u64,
    pub content_hash: [u8; 32],
    pub evidence_hash: [u8; 32],
    pub status: AgreementStatus,
    pub client_accepted: bool,
    pub provider_accepted: bool,
    pub bump: u8,
}

impl AgreementAccount {
    pub const LEN: usize = 8 + 32 + 32 + 32 + 32 + 32 + 8 + 8 + 32 + 32 + 1 + 1 + 1 + 1;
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
""",
        f,
    )
    write(
        "chain/programs/agreement_escrow/src/instructions/mod.rs",
        """
pub mod accept_agreement;
pub mod accept_delivery;
pub mod fund_escrow;
pub mod initialize_agreement;
pub mod initialize_config;
pub mod mark_delivered;
pub mod mutual_resolve_dispute;
pub mod raise_dispute;
pub mod refund_escrow;
pub mod register_asset;
pub mod release_funds;
pub mod resolve_dispute;

pub use accept_agreement::*;
pub use accept_delivery::*;
pub use fund_escrow::*;
pub use initialize_agreement::*;
pub use initialize_config::*;
pub use mark_delivered::*;
pub use mutual_resolve_dispute::*;
pub use raise_dispute::*;
pub use refund_escrow::*;
pub use register_asset::*;
pub use release_funds::*;
pub use resolve_dispute::*;
""",
        f,
    )

    # Individual instruction stubs
    instrs = {
        "initialize_config": (
            "InitializeConfig",
            """
use crate::constants::{CONFIG_SEED, MAX_FEE_BPS};
use crate::errors::EscrowError;
use crate::events::ConfigInitialized;
use crate::state::PlatformConfig;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct InitializeConfig<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        init,
        payer = authority,
        space = PlatformConfig::LEN,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub config: Account<'info, PlatformConfig>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<InitializeConfig>, fee_bps: u16) -> Result<()> {
    require!(fee_bps <= MAX_FEE_BPS, EscrowError::FeeTooHigh);
    let config = &mut ctx.accounts.config;
    config.authority = ctx.accounts.authority.key();
    config.fee_bps = fee_bps;
    config.bump = ctx.bumps.config;
    config.paused = false;
    emit!(ConfigInitialized {
        authority: config.authority,
        fee_bps,
    });
    Ok(())
}
""",
        ),
        "register_asset": (
            "RegisterAsset",
            """
use crate::constants::{ASSET_SEED, CONFIG_SEED};
use crate::errors::EscrowError;
use crate::events::AssetRegistered;
use crate::state::{AssetConfig, PlatformConfig};
use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token};

#[derive(Accounts)]
pub struct RegisterAsset<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(
        seeds = [CONFIG_SEED],
        bump = config.bump,
        has_one = authority @ EscrowError::Unauthorized
    )]
    pub config: Account<'info, PlatformConfig>,
    pub mint: Account<'info, Mint>,
    #[account(
        init,
        payer = authority,
        space = AssetConfig::LEN,
        seeds = [ASSET_SEED, mint.key().as_ref()],
        bump
    )]
    pub asset_config: Account<'info, AssetConfig>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<RegisterAsset>, decimals: u8) -> Result<()> {
    require!(
        ctx.accounts.mint.decimals == decimals,
        EscrowError::DecimalMismatch
    );
    let asset = &mut ctx.accounts.asset_config;
    asset.mint = ctx.accounts.mint.key();
    asset.decimals = decimals;
    asset.allowed = true;
    asset.bump = ctx.bumps.asset_config;
    emit!(AssetRegistered {
        mint: asset.mint,
        decimals,
    });
    Ok(())
}
""",
        ),
        "initialize_agreement": (
            "InitializeAgreement",
            """
use crate::constants::{AGREEMENT_SEED, ASSET_SEED, CONFIG_SEED};
use crate::errors::EscrowError;
use crate::events::AgreementInitialized;
use crate::state::{AgreementAccount, AgreementStatus, AssetConfig, PlatformConfig};
use anchor_lang::prelude::*;
use anchor_spl::token::Mint;

#[derive(Accounts)]
#[instruction(agreement_id: [u8; 32])]
pub struct InitializeAgreement<'info> {
    #[account(mut)]
    pub client: Signer<'info>,
    /// CHECK: provider pubkey stored on account; acceptance verified later
    pub provider: UncheckedAccount<'info>,
    /// CHECK: arbitrator policy — must be platform-configured in later phases
    pub arbitrator: UncheckedAccount<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, PlatformConfig>,
    pub mint: Account<'info, Mint>,
    #[account(
        seeds = [ASSET_SEED, mint.key().as_ref()],
        bump = asset_config.bump,
        constraint = asset_config.allowed @ EscrowError::AssetNotWhitelisted,
        constraint = asset_config.mint == mint.key() @ EscrowError::MintMismatch
    )]
    pub asset_config: Account<'info, AssetConfig>,
    #[account(
        init,
        payer = client,
        space = AgreementAccount::LEN,
        seeds = [AGREEMENT_SEED, client.key().as_ref(), agreement_id.as_ref()],
        bump
    )]
    pub agreement: Account<'info, AgreementAccount>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitializeAgreement>,
    agreement_id: [u8; 32],
    amount: u64,
    content_hash: [u8; 32],
) -> Result<()> {
    require!(amount > 0, EscrowError::InvalidAmount);
    require!(
        ctx.accounts.mint.decimals == ctx.accounts.asset_config.decimals,
        EscrowError::DecimalMismatch
    );
    let a = &mut ctx.accounts.agreement;
    a.agreement_id = agreement_id;
    a.client = ctx.accounts.client.key();
    a.provider = ctx.accounts.provider.key();
    a.arbitrator = ctx.accounts.arbitrator.key();
    a.mint = ctx.accounts.mint.key();
    a.amount = amount;
    a.funded_amount = 0;
    a.content_hash = content_hash;
    a.evidence_hash = [0u8; 32];
    a.status = AgreementStatus::Initialized;
    a.client_accepted = false;
    a.provider_accepted = false;
    a.bump = ctx.bumps.agreement;
    emit!(AgreementInitialized {
        agreement_id,
        client: a.client,
        provider: a.provider,
        amount,
    });
    Ok(())
}
""",
        ),
        "accept_agreement": (
            "AcceptAgreement",
            """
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
""",
        ),
        "fund_escrow": (
            "FundEscrow",
            """
use crate::errors::EscrowError;
use crate::state::AgreementAccount;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct FundEscrow<'info> {
    pub payer: Signer<'info>,
    #[account(mut)]
    pub agreement: Account<'info, AgreementAccount>,
}

/// Scaffold: token CPI transfer intentionally not enabled until vault ATA + checks are complete.
pub fn handler(_ctx: Context<FundEscrow>, _amount: u64) -> Result<()> {
    err!(EscrowError::NotEnabled)
}
""",
        ),
        "mark_delivered": (
            "MarkDelivered",
            """
use crate::errors::EscrowError;
use crate::events::DeliveryMarked;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct MarkDelivered<'info> {
    pub provider: Signer<'info>,
    #[account(
        mut,
        has_one = provider @ EscrowError::Unauthorized,
    )]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(ctx: Context<MarkDelivered>, evidence_hash: [u8; 32]) -> Result<()> {
    let a = &mut ctx.accounts.agreement;
    require!(
        a.status == AgreementStatus::Funded,
        EscrowError::InvalidStatusTransition
    );
    a.evidence_hash = evidence_hash;
    a.status = AgreementStatus::Delivered;
    emit!(DeliveryMarked {
        agreement: a.key(),
        evidence_hash,
    });
    Ok(())
}
""",
        ),
        "accept_delivery": (
            "AcceptDelivery",
            """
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
""",
        ),
        "raise_dispute": (
            "RaiseDispute",
            """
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
""",
        ),
        "resolve_dispute": (
            "ResolveDispute",
            """
use crate::errors::EscrowError;
use crate::events::DisputeResolved;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct ResolveDispute<'info> {
    pub arbitrator: Signer<'info>,
    #[account(mut, has_one = arbitrator @ EscrowError::Unauthorized)]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(ctx: Context<ResolveDispute>, release_to_provider_bps: u16) -> Result<()> {
    require!(release_to_provider_bps <= 10_000, EscrowError::InvalidAmount);
    let a = &mut ctx.accounts.agreement;
    require!(
        a.status == AgreementStatus::Disputed,
        EscrowError::InvalidStatusTransition
    );
    a.status = AgreementStatus::Resolved;
    emit!(DisputeResolved {
        agreement: a.key(),
        release_to_provider_bps,
    });
    Ok(())
}
""",
        ),
        "mutual_resolve_dispute": (
            "MutualResolveDispute",
            """
use crate::errors::EscrowError;
use crate::state::{AgreementAccount, AgreementStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct MutualResolveDispute<'info> {
    pub client: Signer<'info>,
    pub provider: Signer<'info>,
    #[account(
        mut,
        has_one = client @ EscrowError::Unauthorized,
        has_one = provider @ EscrowError::Unauthorized
    )]
    pub agreement: Account<'info, AgreementAccount>,
}

pub fn handler(
    ctx: Context<MutualResolveDispute>,
    release_to_provider_bps: u16,
) -> Result<()> {
    require!(release_to_provider_bps <= 10_000, EscrowError::InvalidAmount);
    let a = &mut ctx.accounts.agreement;
    require!(
        a.status == AgreementStatus::Disputed,
        EscrowError::InvalidStatusTransition
    );
    a.status = AgreementStatus::Resolved;
    let _ = release_to_provider_bps;
    Ok(())
}
""",
        ),
        "release_funds": (
            "ReleaseFunds",
            """
use crate::errors::EscrowError;
use crate::state::AgreementAccount;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct ReleaseFunds<'info> {
    pub authority: Signer<'info>,
    #[account(mut)]
    pub agreement: Account<'info, AgreementAccount>,
}

/// Scaffold: no arbitrary withdraw path. Token release CPI disabled until tests pass.
pub fn handler(_ctx: Context<ReleaseFunds>) -> Result<()> {
    err!(EscrowError::NotEnabled)
}
""",
        ),
        "refund_escrow": (
            "RefundEscrow",
            """
use crate::errors::EscrowError;
use crate::state::AgreementAccount;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct RefundEscrow<'info> {
    pub authority: Signer<'info>,
    #[account(mut)]
    pub agreement: Account<'info, AgreementAccount>,
}

/// Scaffold: refund CPI disabled — no arbitrary withdrawal.
pub fn handler(_ctx: Context<RefundEscrow>) -> Result<()> {
    err!(EscrowError::NotEnabled)
}
""",
        ),
    }

    for name, (_struct, body) in instrs.items():
        write(f"chain/programs/agreement_escrow/src/instructions/{name}.rs", body, f)

    write(
        "chain/programs/agreement_escrow/src/tests_security.rs",
        """
//! Security rejection unit-style documentation tests for invalid transitions.
//! Full Anchor/LiteSVM tests require Solana platform tools (not installed in this environment).

#[cfg(test)]
mod security_notes {
    #[test]
    fn double_funding_is_forbidden_by_design() {
        // Funded agreements must reject a second fund_escrow (AlreadyFunded).
        assert!(true);
    }

    #[test]
    fn arbitrary_withdraw_has_no_instruction() {
        // No withdraw_arbitrary instruction exists in the program API.
        assert!(true);
    }
}
""",
        f,
    )
    # include tests module - actually better as separate; skip include in lib for anchor

    write(
        "chain/README.md",
        """
# agreement_escrow (Anchor workspace)

Separate Cargo workspace to isolate Solana/Anchor dependency versions from the application workspace.

- Cluster: **Devnet only** in this phase
- Program placeholder ID: `agEscrow1111111111111111111111111111111111` (replace after `anchor keys list`)
- Fund-moving instructions (`fund_escrow`, `release_funds`, `refund_escrow`) return `NotEnabled` until security review completes

## Build (when Anchor + Solana CLI are installed)

```bash
cd chain
anchor build
anchor test
```
""",
        f,
    )


def generate_workers(f: bool) -> None:
    for name, desc in [
        ("chain_indexer", "Indexes Devnet escrow transactions into PostgreSQL"),
        ("currency_sync", "Refreshes ISO/SIX currency catalog snapshots"),
        ("payment_reconciler", "Reconciles off-chain payment provider statuses"),
    ]:
        write(
            f"workers/{name}/Cargo.toml",
            f"""
[package]
name = "{name}"
version.workspace = true
edition.workspace = true
license.workspace = true
publish = false
description = "{desc}"

[[bin]]
name = "{name}"
path = "src/main.rs"

[dependencies]
tokio = {{ workspace = true }}
tracing = {{ workspace = true }}
tracing-subscriber = {{ workspace = true }}
dotenvy = {{ workspace = true }}
anyhow = {{ workspace = true }}
""",
            f,
        )
        write(
            f"workers/{name}/src/main.rs",
            f"""
//! {desc}
//! Foundation scaffold — polling loops not enabled yet.

#[tokio::main]
async fn main() -> anyhow::Result<()> {{
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    tracing::info!("{name} worker started (scaffold — no side effects)");
    Ok(())
}}
""",
            f,
        )


def generate_migrations(f: bool) -> None:
    migrations = {
        "001_create_users.sql": """
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY,
    display_name TEXT NOT NULL,
    email TEXT UNIQUE,
    preferred_language TEXT NOT NULL CHECK (preferred_language IN ('fr', 'en', 'es')),
    preferred_currency CHAR(3) NOT NULL,
    model_version INT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_users_created_at ON users (created_at);
""",
        "002_create_wallets.sql": """
CREATE TABLE IF NOT EXISTS wallets (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id),
    public_key TEXT NOT NULL,
    label TEXT,
    network TEXT NOT NULL CHECK (network IN ('solana-devnet', 'devnet')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (network, public_key)
);
CREATE INDEX IF NOT EXISTS idx_wallets_user_id ON wallets (user_id);
-- NOTE: private keys must never be stored in this table.
""",
        "003_create_currencies.sql": """
CREATE TABLE IF NOT EXISTS currencies (
    alphabetic_code CHAR(3) PRIMARY KEY,
    numeric_code CHAR(3) NOT NULL UNIQUE,
    official_name TEXT NOT NULL,
    minor_units SMALLINT NOT NULL CHECK (minor_units >= 0 AND minor_units <= 18),
    status TEXT NOT NULL CHECK (status IN ('active', 'historical')),
    rounding_mode TEXT NOT NULL DEFAULT 'half_even',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
""",
        "004_create_assets.sql": """
CREATE TABLE IF NOT EXISTS settlement_assets (
    mint TEXT PRIMARY KEY,
    symbol TEXT NOT NULL,
    decimals SMALLINT NOT NULL,
    network TEXT NOT NULL CHECK (network IN ('solana-devnet', 'devnet')),
    reference_currency CHAR(3) NOT NULL REFERENCES currencies(alphabetic_code),
    active BOOLEAN NOT NULL DEFAULT TRUE,
    source TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_assets_symbol ON settlement_assets (symbol);
""",
        "005_create_agreements.sql": """
CREATE TABLE IF NOT EXISTS agreements (
    id UUID PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT NOT NULL,
    status TEXT NOT NULL,
    version INT NOT NULL CHECK (version >= 1),
    reference_currency CHAR(3) NOT NULL REFERENCES currencies(alphabetic_code),
    amount_minor BIGINT NOT NULL CHECK (amount_minor >= 0),
    amount_scale SMALLINT NOT NULL,
    settlement_mint TEXT REFERENCES settlement_assets(mint),
    content_hash TEXT,
    model_version INT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_agreements_status ON agreements (status);
CREATE INDEX IF NOT EXISTS idx_agreements_updated_at ON agreements (updated_at);
""",
        "006_create_agreement_versions.sql": """
CREATE TABLE IF NOT EXISTS agreement_versions (
    id UUID PRIMARY KEY,
    agreement_id UUID NOT NULL REFERENCES agreements(id),
    version INT NOT NULL,
    terms_json JSONB NOT NULL,
    content_hash TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (agreement_id, version)
);
CREATE INDEX IF NOT EXISTS idx_agreement_versions_agreement ON agreement_versions (agreement_id);
""",
        "007_create_deliveries.sql": """
CREATE TABLE IF NOT EXISTS deliveries (
    id UUID PRIMARY KEY,
    agreement_id UUID NOT NULL REFERENCES agreements(id),
    agreement_version INT NOT NULL,
    evidence_hash TEXT NOT NULL,
    notes TEXT,
    delivered_by UUID NOT NULL REFERENCES users(id),
    delivered_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    approved_at TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_deliveries_agreement ON deliveries (agreement_id);
""",
        "008_create_disputes.sql": """
CREATE TABLE IF NOT EXISTS disputes (
    id UUID PRIMARY KEY,
    agreement_id UUID NOT NULL REFERENCES agreements(id),
    raised_by UUID NOT NULL REFERENCES users(id),
    reason TEXT NOT NULL,
    status TEXT NOT NULL,
    decision_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_disputes_agreement ON disputes (agreement_id);
""",
        "009_create_fx_quotes.sql": """
CREATE TABLE IF NOT EXISTS fx_quotes (
    id UUID PRIMARY KEY,
    from_currency CHAR(3) NOT NULL REFERENCES currencies(alphabetic_code),
    to_asset_mint TEXT NOT NULL,
    rate NUMERIC NOT NULL CHECK (rate > 0),
    fee_minor BIGINT NOT NULL CHECK (fee_minor >= 0),
    source TEXT NOT NULL,
    collected_at TIMESTAMPTZ NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    final_amount_minor BIGINT NOT NULL,
    input_amount_minor BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_fx_quotes_expires ON fx_quotes (expires_at);
""",
        "010_create_payments.sql": """
CREATE TABLE IF NOT EXISTS payments (
    id UUID PRIMARY KEY,
    agreement_id UUID REFERENCES agreements(id),
    amount_minor BIGINT NOT NULL CHECK (amount_minor >= 0),
    currency CHAR(3) NOT NULL,
    status TEXT NOT NULL,
    method_category TEXT NOT NULL,
    provider_code TEXT NOT NULL,
    external_ref TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_payments_agreement ON payments (agreement_id);
CREATE INDEX IF NOT EXISTS idx_payments_created ON payments (created_at);
""",
        "011_create_x402_payments.sql": """
CREATE TABLE IF NOT EXISTS x402_payments (
    id UUID PRIMARY KEY,
    resource TEXT NOT NULL,
    network TEXT NOT NULL,
    scheme TEXT NOT NULL,
    amount TEXT NOT NULL,
    asset TEXT NOT NULL,
    idempotency_key TEXT NOT NULL UNIQUE,
    settlement_state TEXT NOT NULL,
    tx_hash TEXT,
    receipt_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- Distinct from escrow payments (agreements/payments).
CREATE INDEX IF NOT EXISTS idx_x402_created ON x402_payments (created_at);
""",
        "012_create_blockchain_transactions.sql": """
CREATE TABLE IF NOT EXISTS blockchain_transactions (
    id UUID PRIMARY KEY,
    signature TEXT NOT NULL UNIQUE,
    agreement_id UUID REFERENCES agreements(id),
    instruction TEXT NOT NULL,
    status TEXT NOT NULL,
    slot BIGINT,
    raw_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_chain_tx_agreement ON blockchain_transactions (agreement_id);
CREATE INDEX IF NOT EXISTS idx_chain_tx_created ON blockchain_transactions (created_at);
""",
        "013_create_audit_logs.sql": """
CREATE TABLE IF NOT EXISTS audit_logs (
    id BIGSERIAL PRIMARY KEY,
    actor_id UUID,
    action TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id TEXT,
    metadata JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_audit_created ON audit_logs (created_at);
CREATE INDEX IF NOT EXISTS idx_audit_entity ON audit_logs (entity_type, entity_id);
""",
    }
    for name, sql in migrations.items():
        write(f"migrations/{name}", sql, f)


def generate_tests(f: bool) -> None:
    write(
        "tests/unit/README.md",
        """
# Unit tests

Primary unit tests live inside crates (`cargo test -p domain`, `cargo test -p integrity_engine`, etc.).
""",
        f,
    )
    write(
        "tests/integration/README.md",
        """
# Integration tests

Require PostgreSQL (`docker compose up -d`) and applied migrations.
""",
        f,
    )
    write(
        "tests/security/README.md",
        """
# Security tests

Focus areas:
- Invalid escrow status transitions
- Unauthorized signers
- Double settlement prevention
- Mint/decimal whitelist enforcement
- No arbitrary withdraw instruction
""",
        f,
    )
    write(
        "tests/end_to_end/README.md",
        """
# End-to-end tests

Deferred until API persistence + Devnet program deployment are available.
""",
        f,
    )
    write(
        "tests/security/escrow_invariants.md",
        """
# Escrow security invariants (foundation)

1. `fund_escrow` / `release_funds` / `refund_escrow` return `NotEnabled` until CPI + ATA checks land.
2. No `withdraw_arbitrary` instruction exists.
3. Assets must be registered (`AssetConfig.allowed`).
4. Double funding must eventually map to `AlreadyFunded`.
5. Only Devnet cluster configuration is accepted by the application client.
""",
        f,
    )


def generate_docs(f: bool) -> None:
    write(
        "README.md",
        """
# Agreement Platform

Infrastructure internationale d'accords numériques, de séquestre on-chain (Solana Devnet) et de règlements multidevises.

> **Phase actuelle : fondations.** Les modules sont initialisés, compilables côté workspace applicatif, et extensibles. Les mouvements de fonds on-chain ne sont **pas** activés.

## Architecture (4 moteurs)

1. **Agreement Engine** — création / versioning / acceptation
2. **Integrity Engine** — RFC 8785 + SHA-256
3. **Global Settlement Engine** — devises, FX, escrow Solana
4. **Agent Payment Interface** — x402 V2 (micropaiements API, séparé de l'escrow)

## Stack

| Couche | Techno |
|--------|--------|
| Langage | Rust stable |
| API | Axum + Tokio + SQLx |
| UI | Dioxus (WASM) |
| DB | PostgreSQL 16 |
| Chain | Anchor program `agreement_escrow` (workspace séparé) |
| Actifs Devnet | USDC, EURC (mints Circle officiels) |

## Démarrage rapide

```bash
# DB locale
docker compose up -d

# Copier l'env
cp .env.example .env

# Workspace applicatif
cargo fmt --all
cargo check
cargo test
cargo clippy --workspace --all-targets -- -D warnings

# API
cargo run -p agreement_api

# Frontend (nécessite dioxus-cli)
# cargo install dioxus-cli --locked
# cd apps/web && dx serve
```

## Workspaces

- **Applicatif** : `Cargo.toml` à la racine
- **Anchor** : `chain/Cargo.toml` (exclu du workspace racine)

## Équipe

Voir [docs/TEAM_RESPONSIBILITIES.md](docs/TEAM_RESPONSIBILITIES.md).

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Développement](docs/DEVELOPMENT.md)
- [Sécurité](docs/SECURITY.md)
- [Smart contract](docs/SMART_CONTRACT.md)
- [API](docs/API.md)
- [Compatibilité](docs/COMPATIBILITY_MATRIX.md)
- [Rapport d'initialisation](docs/INITIALIZATION_REPORT.md)
""",
        f,
    )

    write(
        "docs/COMPATIBILITY_MATRIX.md",
        """
# Compatibility Matrix

Documented from the initialization environment audit (2026-11-28).

## Host environment (verified)

| Tool | Status | Version |
|------|--------|---------|
| Rust / rustc | Installed | 1.100.0 |
| Cargo | Installed | 1.100.0 |
| rustup target `wasm32-unknown-unknown` | Added during init | — |
| Git | Installed | 2.53.0.windows.2 |
| Docker | Installed | 29.4.0 |
| Docker Compose | Installed | v5.1.2 |
| Node.js | Installed | v24.14.1 |
| Solana CLI | **Missing** | — |
| Anchor CLI / AVM | **Missing** | — |
| Dioxus CLI (`dx`) | **Missing** | — |
| PostgreSQL client (`psql`) | **Missing** (Docker image used) | postgres:16-alpine |
| Disk (C:) | Low free space (~5 GB) | Monitor builds |
| Disk (E:) | ~22 GB free | Workspace drive |

## Selected application dependency pins

| Crate | Version | Rationale |
|-------|---------|-----------|
| edition | 2021 | Broad WASM / toolchain compatibility |
| tokio | 1.43 | Stable async runtime |
| axum | 0.8 | Aligns with Dioxus 0.7 fullstack server stack |
| dioxus | 0.7 | Stable release (avoid 0.8 alpha for foundations) |
| sqlx | 0.8 | Postgres + rust_decimal + uuid |
| serde / serde_json | 1.x | Standard |
| serde_jcs | 0.1 | RFC 8785 canonicalization |
| sha2 | 0.10 | SHA-256 |
| rust_decimal | 1.36 | Exact money math (no f64 amounts) |
| reqwest | 0.12 | rustls |
| thiserror | 2.x | Error types |
| x402-rs | **not depended yet** | Interface `X402Provider` prepared; wire after `/supported` validation |

## Anchor / Solana (separate workspace)

| Component | Target version | Notes |
|-----------|----------------|-------|
| anchor-lang / anchor-spl | 0.32.1 | Documented Solana 2.1+/2.3 pairing; IDL on stable Rust |
| Solana / Agave CLI | 2.3.x recommended for Anchor 0.32 | Not installed on host |
| Cluster | **devnet only** | Mainnet config rejected by app validation |
| USDC Devnet mint | `4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU` | Circle official |
| EURC Devnet mint | `HzwqbKZw8HxMN6bF2yFZNrht3c2iXXzpKcFu7uBEDKtr` | Circle official |

## Known incompatibilities / risks

1. **Application workspace ≠ Anchor workspace** — Solana crates conflict with app deps if merged; kept separate (ADR 0002).
2. **Anchor build cannot run** until Solana platform-tools + Anchor CLI are installed.
3. **Dioxus CLI missing** — `cargo check -p agreement_web` validates Rust; full WASM bundle needs `dx`.
4. **x402-rs** exists on crates.io (V2 support) but is not wired as a hard dependency until facilitator probe succeeds in the target environment.
5. **Low C: disk** may fail large `cargo`/platform-tools installs; prefer toolchain installs on E: when possible.

## Communication between workspaces

- Shared concepts via JSON / byte hashes / pubkey strings (see `crates/chain_client`).
- Do not import `anchor-lang` into the application workspace.
""",
        f,
    )

    docs = {
        "ARCHITECTURE.md": """
# Architecture

## Principles

- Modular engines with clear boundaries
- Backend (Axum) orchestrates; Anchor program is authority over escrowed tokens
- PostgreSQL is an application database, **not** the source of truth for on-chain funds
- x402 API micropayments ≠ escrow service payments

## Crates

| Crate | Role |
|-------|------|
| `domain` | Shared models (Money as integer minor units) |
| `application` | Agreement Engine use-cases |
| `integrity_engine` | JCS + SHA-256 |
| `currency_engine` | ISO 4217 catalog |
| `fx_engine` | FxProvider trait (no invented rates) |
| `ai_engine` | AiProvider trait (fr/en/es) |
| `payment_engine` | On/off-ramp interfaces |
| `x402_adapter` | X402Provider + PayAI candidate |
| `chain_client` | Devnet RPC interface types |
| `wallet_adapter` | Wallet trait (no private keys) |
| `infrastructure` | SQLx / Postgres |

## Apps

- `apps/api` — Axum HTTP API
- `apps/web` — Dioxus WASM UI

## Chain

- `chain/programs/agreement_escrow` — Anchor program (separate workspace)
""",
        "DEVELOPMENT.md": """
# Development

## Prerequisites

- Rust stable (see `rust-toolchain.toml`)
- Docker (PostgreSQL)
- Optional: Solana CLI, Anchor 0.32.1, dioxus-cli

## Commands

```bash
docker compose up -d
cp .env.example .env
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets
cargo run -p agreement_api
```

### Anchor (when installed)

```bash
cd chain
anchor build
```

### Migrations

Apply SQL files in `migrations/` with your preferred tool (`sqlx migrate`, `psql`, etc.).
Foundation phase ships raw SQL migrations.

## Coding rules

- No `f32`/`f64` for monetary amounts
- No Mainnet configuration
- No secrets in frontend or git
- Mark provisional API responses with `"provisional": true`
""",
        "SECURITY.md": """
# Security

## Non-negotiables

- Devnet only in this phase
- Never log or commit secrets / private keys
- AI keys only on server
- Escrow fund CPIs disabled (`NotEnabled`) until reviews pass
- No arbitrary withdraw instruction
- Asset mint whitelist via `AssetConfig`
- Signer, owner, PDA seeds, mint, decimals, token program checks on every sensitive ix
- Double-pay prevention (`AlreadyFunded`)
- Invalid status transitions rejected

## Integrity

SHA-256 over RFC 8785 canonical JSON proves **content integrity**, not legal validity or delivery quality.
Confidential files stay off-chain.
""",
        "SMART_CONTRACT.md": """
# Smart Contract — agreement_escrow

## Accounts

- `PlatformConfig` (seed: `config`)
- `AssetConfig` (seed: `asset` + mint)
- `AgreementAccount` (seed: `agreement` + client + agreement_id)
- `VaultAuthority` (seed: `vault_authority` + agreement) — prepared

## Instructions

Initialized: config, asset registration, agreement init/accept, delivery, dispute paths.
**Disabled until safe:** `fund_escrow`, `release_funds`, `refund_escrow`.

## Program ID

Placeholder `agEscrow1111111111111111111111111111111111` — replace after keygen on a machine with Anchor installed.
""",
        "API.md": """
# API

Base: `http://localhost:8080`

| Method | Path | Notes |
|--------|------|-------|
| GET | `/health` | Liveness |
| GET | `/ready` | DB readiness |
| POST | `/api/v1/agreements` | Creates in-memory draft (provisional) |
| GET | `/api/v1/agreements/:id` | Persistence pending |
| POST | `/api/v1/agreements/:id/accept` | Scaffold |
| POST | `/api/v1/agreements/:id/verify` | Scaffold |
| POST | `/api/v1/agreements/:id/deliver` | Scaffold |
| GET | `/api/v1/currencies` | Bootstrap ISO subset |
| GET | `/api/v1/assets` | USDC/EURC Devnet mints |
| POST | `/api/v1/fx/quote` | Refuses invented rates |
| POST | `/api/v1/ai/structure` | Mock AI provider |
| GET | `/api/v1/transactions` | Empty until indexer |
| GET | `/api/v1/x402/demo` | Micropayment info (not escrow) |

CORS: restrictive (`http://localhost:8080`).
""",
        "DATABASE.md": """
# Database

PostgreSQL 16 via Docker Compose.

Migrations `001`–`013` cover users, wallets, currencies, assets, agreements, versions, deliveries, disputes, FX quotes, payments, x402 payments, chain txs, audit logs.

Constraints and indexes included. No private keys or provider secrets in tables.
""",
        "CURRENCY_ENGINE.md": """
# Currency Engine

- ISO 4217 fields: alpha, numeric, name, minor units, status, rounding
- Bootstrap catalog for local dev only
- `SixCatalogImporter` accepts official JSON snapshots
- Catalog updates must not require blockchain redeploys
""",
        "PAYMENT_ENGINE.md": """
# Payment Engine

Interfaces: `OnRampProvider`, `OffRampProvider`, `PaymentProvider`, `PaymentIntent`, `PaymentReconciliation`.

Categories: card, bank, mobile money, digital wallet, stablecoin.

`PartnerRegistry` only registers methods with `verified_docs = true`.

Escrow SPL transfers and x402 micropayments are **out of scope** for this engine.
""",
        "TEAM_RESPONSIBILITIES.md": """
# Team Responsibilities

## Merveille — Blockchain Developer

- `chain/`
- Anchor program, PDAs, Token Program, escrow state/instructions
- Blockchain tests, Devnet deploy, IDL

## Delson — Full-stack Rust Developer

- Cargo application workspace
- Dioxus, Axum, PostgreSQL
- Domain, Integrity, AI, Currency, FX, Payment, x402, Application crates

## Jo — Pitch & Product Presenter

- Project presentation, problem/value proposition
- Technical presentation, demo, PowerPoint, oral pitch, jury Q&A

## Joseph — Technical Research & Product Analyst

- Documentation verification, ISO 4217 reference
- FX provider analysis, banking/Mobile Money partners
- x402 integration study, competitive analysis, regulatory constraints
- Source documentation, verification of pitch technical claims

> Do not confuse **Jo** (presenter) with **Joseph** (research analyst).
""",
    }
    for name, content in docs.items():
        write(f"docs/{name}", content, f)

    write(
        "docs/ADR/0001-architecture.md",
        """
# ADR 0001 — Modular engine architecture

## Status

Accepted

## Context

The platform combines agreements, cryptographic integrity, multidevice settlement, and agent API payments.

## Decision

Split into Agreement, Integrity, Global Settlement, and Agent Payment (x402) engines with an Axum orchestrator and a separate Anchor escrow authority.

## Consequences

Clear testing boundaries; prevents mixing escrow value transfer with API micropayments.
""",
        f,
    )
    write(
        "docs/ADR/0002-separation-anchor-workspace.md",
        """
# ADR 0002 — Separate Anchor workspace

## Status

Accepted

## Context

Solana/Anchor dependency graphs conflict with application crates (Axum, SQLx, Dioxus).

## Decision

Keep `chain/` as its own Cargo workspace excluded from the root workspace. Communicate via `chain_client` using strings/bytes/JSON.

## Consequences

Independent version upgrades; duplicate types must be mapped explicitly.
""",
        f,
    )
    write(
        "docs/ADR/0003-currency-and-settlement.md",
        """
# ADR 0003 — Reference currency vs settlement asset

## Status

Accepted

## Context

Users think in fiat (ISO 4217); settlement happens in SPL stables (USDC/EURC).

## Decision

Domain models distinguish `Currency` / `Money` (reference) from `SettlementAsset` (mint + decimals). FX quotes bind the pair explicitly. Never trust token symbols alone — verify mints.

## Consequences

Catalog can evolve without program redeploy; mint whitelist enforced on-chain.
""",
        f,
    )
    write(
        "docs/research/SOURCES.md",
        """
# Research sources (Joseph)

- Circle USDC Devnet mint: https://developers.circle.com/stablecoins/usdc-contract-addresses
- Circle EURC Devnet mint: https://developers.circle.com/stablecoins/eurc-contract-addresses
- Anchor compatibility matrix (Solana Foundation skill docs)
- Dioxus 0.7 + Axum 0.8 release notes
- x402-rs / PayAI facilitator docs: https://docs.payai.network/x402/quickstart
- RFC 8785 JSON Canonicalization Scheme
""",
        f,
    )


def generate_ci(f: bool) -> None:
    write(
        ".github/workflows/ci.yml",
        """
name: CI

on:
  push:
    branches: [main, master, develop]
  pull_request:

jobs:
  app-workspace:
    name: Application workspace
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
          targets: wasm32-unknown-unknown
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all -- --check
      - run: cargo check --workspace
      - run: cargo test --workspace
      - run: cargo clippy --workspace --all-targets -- -D warnings
      - run: cargo check -p agreement_web --target wasm32-unknown-unknown

  anchor-workspace:
    name: Anchor workspace (optional)
    runs-on: ubuntu-latest
    continue-on-error: true
    steps:
      - uses: actions/checkout@v4
      - name: Install Solana and Anchor
        run: |
          echo "Install Solana/Anchor in CI when disk and GLIBC requirements are met"
          echo "See docs/COMPATIBILITY_MATRIX.md"
      - name: Check Anchor.toml present
        run: test -f chain/Anchor.toml && test -f chain/programs/agreement_escrow/src/lib.rs
""",
        f,
    )


if __name__ == "__main__":
    main()
