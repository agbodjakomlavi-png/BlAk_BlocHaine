//! Integrity Engine — cryptographic fingerprints over canonical JSON (RFC 8785).
//!
//! SHA-256 proves content integrity of a canonical byte sequence.
//! It is NOT legal proof of contract validity or delivery performance.
//! Confidential documents must remain off-chain; only hashes are stored on-chain.

use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum IntegrityError {
    #[error("canonicalization failed: {0}")]
    Canonicalize(String),
    #[error("hash mismatch")]
    HashMismatch,
    #[error("invalid hex encoding")]
    InvalidHex,
}

pub type IntegrityResult<T> = Result<T, IntegrityError>;

/// Canonicalize a JSON value per RFC 8785 (JCS).
pub fn canonicalize_json(value: &serde_json::Value) -> IntegrityResult<String> {
    serde_jcs::to_string(value).map_err(|e| IntegrityError::Canonicalize(e.to_string()))
}

pub fn calculate_sha256(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex::encode(hasher.finalize())
}

pub fn verify_sha256(data: &[u8], expected_hex: &str) -> IntegrityResult<()> {
    let actual = calculate_sha256(data);
    if actual.eq_ignore_ascii_case(expected_hex) {
        Ok(())
    } else {
        Err(IntegrityError::HashMismatch)
    }
}

pub fn calculate_delivery_hash(
    agreement_id: &str,
    agreement_version: u32,
    evidence_meta: &serde_json::Value,
) -> IntegrityResult<String> {
    let payload = serde_json::json!({
        "agreement_id": agreement_id,
        "agreement_version": agreement_version,
        "evidence": evidence_meta,
    });
    let canonical = canonicalize_json(&payload)?;
    Ok(calculate_sha256(canonical.as_bytes()))
}

pub fn verify_agreement_version(
    terms: &serde_json::Value,
    expected_hash: &str,
) -> IntegrityResult<()> {
    let canonical = canonicalize_json(terms)?;
    verify_sha256(canonical.as_bytes(), expected_hash)
}

pub fn compare_agreement_versions(
    a: &serde_json::Value,
    b: &serde_json::Value,
) -> IntegrityResult<bool> {
    let ca = canonicalize_json(a)?;
    let cb = canonicalize_json(b)?;
    Ok(ca == cb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn canonical_hash_is_deterministic() {
        let v1 = json!({"b": 2, "a": 1});
        let v2 = json!({"a": 1, "b": 2});
        let c1 = canonicalize_json(&v1).unwrap();
        let c2 = canonicalize_json(&v2).unwrap();
        assert_eq!(c1, c2);
        assert_eq!(
            calculate_sha256(c1.as_bytes()),
            calculate_sha256(c2.as_bytes())
        );
    }

    #[test]
    fn verify_roundtrip() {
        let data = b"agreement-platform";
        let h = calculate_sha256(data);
        assert!(verify_sha256(data, &h).is_ok());
        assert!(verify_sha256(data, "deadbeef").is_err());
    }

    #[test]
    fn delivery_hash_stable() {
        let meta = json!({"uri": "ipfs://cid", "mime": "application/pdf"});
        let h1 = calculate_delivery_hash("agr-1", 1, &meta).unwrap();
        let h2 = calculate_delivery_hash("agr-1", 1, &meta).unwrap();
        assert_eq!(h1, h2);
    }

    #[test]
    fn compare_versions() {
        let a = json!({"terms": {"pay": "100"}, "x": true});
        let b = json!({"x": true, "terms": {"pay": "100"}});
        assert!(compare_agreement_versions(&a, &b).unwrap());
    }
}
