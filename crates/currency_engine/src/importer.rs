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
