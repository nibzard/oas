//! Fingerprint module - document hashing and fingerprinting

use crate::canonicalize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Fingerprint of a document
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fingerprint {
    /// SHA-256 hash of canonical JSON (hex-encoded)
    pub sha256: String,
    /// Canonical JSON used for hashing
    pub canonical_json: String,
}

impl Fingerprint {
    /// Create a new fingerprint
    pub fn new(sha256: String, canonical_json: String) -> Self {
        Self {
            sha256,
            canonical_json,
        }
    }

    /// Generate fingerprint for a document
    pub fn from_document(doc: &Value) -> Self {
        let canonical_json = canonicalize::canonicalize(doc);
        let sha256 = hash_sha256(&canonical_json);
        Self {
            sha256,
            canonical_json,
        }
    }

    /// Get the SHA-256 hash
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// Get the canonical JSON
    pub fn canonical_json(&self) -> &str {
        &self.canonical_json
    }
}

impl std::fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "sha256:{}", self.sha256)
    }
}

/// Compute SHA-256 hash of a string
fn hash_sha256(data: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data.as_bytes());
    let result = hasher.finalize();
    hex_encode(&result)
}

/// Encode bytes as hexadecimal string
fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(&mut s, "{:02x}", b).unwrap();
    }
    s
}

/// Errors that can occur during fingerprinting
#[derive(Debug, Error)]
pub enum FingerprintError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Parse error: {0}")]
    ParseError(String),
}

/// Generate fingerprint from a file path
pub fn fingerprint_from_path(path: &std::path::Path) -> Result<Fingerprint, FingerprintError> {
    let doc = crate::parse::load_file(path)
        .map_err(|e| FingerprintError::ParseError(e.to_string()))?;
    Ok(Fingerprint::from_document(&doc))
}

/// Check if two documents have the same fingerprint
pub fn fingerprints_equal(a: &Fingerprint, b: &Fingerprint) -> bool {
    a.sha256 == b.sha256
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_hash_sha256() {
        let hash = hash_sha256("hello");
        // SHA-256 of "hello" is: 2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824
        assert_eq!(hash, "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
    }

    #[test]
    fn test_fingerprint_from_document() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let fp = Fingerprint::from_document(&doc);

        // Should have SHA-256 hash
        assert!(!fp.sha256.is_empty());
        assert_eq!(fp.sha256.len(), 64); // SHA-256 is 64 hex chars

        // Should have canonical JSON
        assert!(!fp.canonical_json.is_empty());
    }

    #[test]
    fn test_fingerprint_deterministic() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let fp1 = Fingerprint::from_document(&doc);
        let fp2 = Fingerprint::from_document(&doc);

        // Same document should produce same fingerprint
        assert_eq!(fp1.sha256, fp2.sha256);
        assert_eq!(fp1.canonical_json, fp2.canonical_json);
    }

    #[test]
    fn test_fingerprint_different_documents() {
        let doc1 = json!({
            "openapi": "3.1.0",
            "info": {"title": "API 1", "version": "1.0.0"}
        });

        let doc2 = json!({
            "openapi": "3.1.0",
            "info": {"title": "API 2", "version": "1.0.0"}
        });

        let fp1 = Fingerprint::from_document(&doc1);
        let fp2 = Fingerprint::from_document(&doc2);

        // Different documents should produce different fingerprints
        assert_ne!(fp1.sha256, fp2.sha256);
    }

    #[test]
    fn test_fingerprint_key_order_independence() {
        // Documents with different key order but same content
        let doc1 = json!({
            "z": 1,
            "a": 2
        });

        let doc2 = json!({
            "a": 2,
            "z": 1
        });

        let fp1 = Fingerprint::from_document(&doc1);
        let fp2 = Fingerprint::from_document(&doc2);

        // Should produce same fingerprint due to canonicalization
        assert_eq!(fp1.sha256, fp2.sha256);
    }

    #[test]
    fn test_fingerprint_display() {
        let doc = json!({"test": "value"});
        let fp = Fingerprint::from_document(&doc);

        let display = format!("{}", fp);
        assert!(display.starts_with("sha256:"));
        assert_eq!(display.len(), 71); // "sha256:" + 64 hex chars
    }

    #[test]
    fn test_fingerprint_sha256_length() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"}
        });

        let fp = Fingerprint::from_document(&doc);

        // SHA-256 should always be 64 hex characters
        assert_eq!(fp.sha256().len(), 64);
    }

    #[test]
    fn test_fingerprints_equal() {
        let doc = json!({"test": "value"});

        let fp1 = Fingerprint::from_document(&doc);
        let fp2 = Fingerprint::from_document(&doc);

        assert!(fingerprints_equal(&fp1, &fp2));
    }

    #[test]
    fn test_fingerprint_known_hash() {
        // Test with a known document to verify hash correctness
        let doc = json!({
            "a": 1,
            "b": 2
        });

        let fp = Fingerprint::from_document(&doc);

        // Canonical form should be: {"a":1,"b":2}
        // SHA-256 of {"a":1,"b":2} can be verified
        assert_eq!(fp.canonical_json, r#"{"a":1,"b":2}"#);

        // Verify hash is valid hex
        assert!(fp.sha256.chars().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn test_hex_encode() {
        let bytes = &[0xDE, 0xAD, 0xBE, 0xEF];
        let hex = hex_encode(bytes);
        assert_eq!(hex, "deadbeef");
    }

    #[test]
    fn test_hex_encode_empty() {
        let bytes = &[];
        let hex = hex_encode(bytes);
        assert_eq!(hex, "");
    }
}
