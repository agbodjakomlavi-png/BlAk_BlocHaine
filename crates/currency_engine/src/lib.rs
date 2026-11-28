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
