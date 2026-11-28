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
        Ok(vec![
            "Ambiguity detection requires a configured AI provider".into(),
        ])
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
        Err(AiEngineError::Provider(
            "not enabled in foundation phase".into(),
        ))
    }

    async fn detect_missing_fields(
        &self,
        _terms: &serde_json::Value,
    ) -> Result<Vec<String>, AiEngineError> {
        Err(AiEngineError::Provider(
            "not enabled in foundation phase".into(),
        ))
    }

    async fn detect_ambiguities(
        &self,
        _terms: &serde_json::Value,
    ) -> Result<Vec<String>, AiEngineError> {
        Err(AiEngineError::Provider(
            "not enabled in foundation phase".into(),
        ))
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
