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
