//! Infrastructure adapters for Agreement Platform.
//!
//! - Neon PostgreSQL is the primary application database (not on-chain fund truth).
//! - Upstash Redis is temporary reconstructible cache only.
//! - Supabase is an optional secondary adapter (disabled by default).
//! - Neon Object Storage is optional until provisioned with free-tier confirmation.

pub mod backup_manager;
pub mod database_manager;
pub mod deployment_manager;
pub mod health;
pub mod redis_manager;
pub mod status;
pub mod storage_manager;
pub mod supabase_adapter;
pub mod update_manager;

pub use backup_manager::*;
pub use database_manager::*;
pub use deployment_manager::*;
pub use health::*;
pub use redis_manager::*;
/// Alias documented as cache_manager in the architecture.
pub use redis_manager as cache_manager;
pub use status::*;
pub use storage_manager::*;
pub use supabase_adapter::*;
pub use update_manager::*;

/// Backward-compatible aliases used by the API before the manager rename.
pub use database_manager::{connect, ping};
