//! Infrastructure adapters (PostgreSQL). Application DB is not the source of truth for on-chain funds.

pub mod db;

pub use db::*;
