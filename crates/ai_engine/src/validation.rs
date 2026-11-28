use crate::AiEngineError;

pub fn validate_generated_json(value: &serde_json::Value) -> Result<(), AiEngineError> {
    if !value.is_object() {
        return Err(AiEngineError::Validation(
            "AI output must be a JSON object".into(),
        ));
    }
    // Reject silent amount invention markers if present without user confirmation flag.
    if let Some(amount) = value.get("amount") {
        if amount.is_number() {
            return Err(AiEngineError::Validation(
                "AI must not emit numeric amounts — amounts require explicit user input".into(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rejects_numeric_amount() {
        assert!(validate_generated_json(&json!({"amount": 100})).is_err());
    }

    #[test]
    fn accepts_object_without_amount() {
        assert!(validate_generated_json(&json!({"provisional": true})).is_ok());
    }
}
