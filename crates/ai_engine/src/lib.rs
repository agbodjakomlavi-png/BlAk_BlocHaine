//! AI Engine — structuring/translation assistance only.
//!
//! AI MUST NEVER: invent amounts, modify accepted terms, arbitrate disputes,
//! or authorize transfers. All outputs require domain validation + user review.

mod prompts;
mod providers;
mod validation;

pub use prompts::*;
pub use providers::*;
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
