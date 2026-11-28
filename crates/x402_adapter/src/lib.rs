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
