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

/// Extract the "surface" of a document - functional fields only
///
/// The surface excludes non-functional fields like descriptions, examples,
/// and documentation that don't affect the API contract or behavior.
///
/// This is useful for semantic hashing - two APIs that differ only in
/// documentation will have the same surface fingerprint.
pub fn extract_surface(doc: &Value) -> Value {
    extract_surface_value(doc, "#")
}

/// Check if a field should be excluded from surface extraction at a given path
fn should_exclude_field(key: &str, parent_pointer: &str) -> bool {
    match key {
        // Documentation fields - always exclude
        "description" | "summary" => true,
        // Examples - always exclude
        "example" | "examples" => true,
        // External documentation - always exclude
        "externalDocs" => true,
        // Title is only functional in /info (required), exclude elsewhere (schemas)
        "title" => !parent_pointer.ends_with("/info"),
        // Vendor documentation extensions
        "x-code-samples" | "x-displayName" | "x-logo" | "x-tagGroups" => true,
        // Everything else is functional
        _ => false,
    }
}

/// Recursive helper for surface extraction with path-aware exclusion
fn extract_surface_value(value: &Value, pointer: &str) -> Value {
    match value {
        Value::Object(obj) => {
            let mut surface = serde_json::Map::new();
            for (key, val) in obj {
                let new_pointer = format!("{}/{}", pointer, key);
                // Skip excluded fields based on key and context
                if should_exclude_field(key, pointer) {
                    continue;
                }
                // Recursively process nested values
                surface.insert(key.clone(), extract_surface_value(val, &new_pointer));
            }
            Value::Object(surface)
        }
        Value::Array(arr) => {
            let surface: Vec<Value> = arr
                .iter()
                .enumerate()
                .map(|(idx, v)| {
                    let new_pointer = format!("{}/{}", pointer, idx);
                    extract_surface_value(v, &new_pointer)
                })
                .collect();
            Value::Array(surface)
        }
        // Scalars are preserved as-is
        Value::Null => Value::Null,
        Value::Bool(b) => Value::Bool(*b),
        Value::Number(n) => Value::Number(n.clone()),
        Value::String(s) => Value::String(s.clone()),
    }
}

/// Generate surface fingerprint (excluding non-functional fields)
///
/// This creates a fingerprint based only on the functional parts of the API,
/// ignoring documentation, examples, and other non-normative content.
pub fn surface_fingerprint(doc: &Value) -> Fingerprint {
    let surface = extract_surface(doc);
    let canonical_json = canonicalize::canonicalize(&surface);
    let sha256 = hash_sha256(&canonical_json);
    Fingerprint {
        sha256,
        canonical_json,
    }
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

    #[test]
    fn test_extract_surface_removes_description() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {
                "title": "Test API",
                "version": "1.0.0",
                "description": "This is a description"
            },
            "paths": {}
        });

        let surface = extract_surface(&doc);

        // Description should be removed
        assert!(!surface.to_string().contains("description"));
        // But other fields preserved
        assert_eq!(surface["info"]["title"], "Test API");
        assert_eq!(surface["info"]["version"], "1.0.0");
    }

    #[test]
    fn test_extract_surface_removes_summary() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {
                        "summary": "Get users",
                        "responses": {}
                    }
                }
            }
        });

        let surface = extract_surface(&doc);

        // Summary should be removed
        assert!(!surface.to_string().contains("summary"));
        // But responses preserved
        assert!(surface["paths"]["/users"]["get"].get("responses").is_some());
    }

    #[test]
    fn test_extract_surface_removes_examples() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {},
                                        "example": {"name": "John"}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let surface = extract_surface(&doc);

        // Example should be removed
        assert!(!surface.to_string().contains("example"));
        // But schema preserved
        assert!(surface["paths"]["/users"]["get"]["responses"]["200"]["content"]["application/json"].get("schema").is_some());
    }

    #[test]
    fn test_surface_fingerprint_ignores_description_changes() {
        let doc1 = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0", "description": "Version 1"},
            "paths": {}
        });

        let doc2 = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0", "description": "Version 2 - different"},
            "paths": {}
        });

        let fp1 = surface_fingerprint(&doc1);
        let fp2 = surface_fingerprint(&doc2);

        // Surface fingerprints should be identical (only description differs)
        assert_eq!(fp1.sha256, fp2.sha256);
    }

    #[test]
    fn test_surface_fingerprint_detects_functional_changes() {
        let doc1 = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {}
        });

        let doc2 = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "2.0.0"},
            "paths": {}
        });

        let fp1 = surface_fingerprint(&doc1);
        let fp2 = surface_fingerprint(&doc2);

        // Surface fingerprints should differ (version is functional)
        assert_ne!(fp1.sha256, fp2.sha256);
    }

    #[test]
    fn test_extract_surface_removes_external_docs() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "externalDocs": {
                "url": "https://example.com/docs",
                "description": "External docs"
            },
            "paths": {}
        });

        let surface = extract_surface(&doc);

        // externalDocs should be removed
        assert!(!surface.to_string().contains("externalDocs"));
        // But other fields preserved
        assert_eq!(surface["info"]["title"], "API");
    }

    #[test]
    fn test_extract_surface_removes_vendor_doc_extensions() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "x-code-samples": [{"lang": "python", "source": "print('hello')"}],
            "x-displayName": "My API",
            "paths": {}
        });

        let surface = extract_surface(&doc);

        // Documentation vendor extensions should be removed
        assert!(!surface.to_string().contains("x-code-samples"));
        assert!(!surface.to_string().contains("x-displayName"));
        // But core fields preserved
        assert_eq!(surface["info"]["title"], "API");
    }

    #[test]
    fn test_extract_surface_preserves_functional_fields() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "parameters": [],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let surface = extract_surface(&doc);

        // Functional fields should be preserved
        assert_eq!(surface["paths"]["/users"]["get"]["operationId"], "getUsers");
        assert!(surface["paths"]["/users"]["get"].get("parameters").is_some());
        assert!(surface["paths"]["/users"]["get"]["responses"].get("200").is_some());
    }

    #[test]
    fn test_surface_vs_full_fingerprint() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {
                "title": "API",
                "version": "1.0.0",
                "description": "A detailed description"
            },
            "paths": {}
        });

        let full_fp = Fingerprint::from_document(&doc);
        let surface_fp = surface_fingerprint(&doc);

        // Surface fingerprint should exclude description, so hashes differ
        assert_ne!(full_fp.sha256, surface_fp.sha256);

        // Surface JSON should not contain description
        assert!(!surface_fp.canonical_json.contains("description"));
        // Full JSON should contain description
        assert!(full_fp.canonical_json.contains("description"));
    }
}
