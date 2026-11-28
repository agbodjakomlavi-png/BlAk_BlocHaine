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
