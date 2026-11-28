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
