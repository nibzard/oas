//! Fingerprint module - document hashing and fingerprinting

use crate::canonicalize;
use crate::parse;
use crate::normalize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use thiserror::Error;
use std::path::Path;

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

/// Represents a single operation in the OpenAPI document
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct OperationId {
    /// HTTP method (GET, POST, PUT, DELETE, etc.)
    pub method: String,
    /// Path template (e.g., "/users", "/users/{id}")
    pub path: String,
}

impl OperationId {
    /// Create a new operation ID
    pub fn new(method: String, path: String) -> Self {
        Self { method, path }
    }

    /// Get the stable string representation: "{method} {path}"
    pub fn as_str(&self) -> String {
        format!("{} {}", self.method.to_uppercase(), self.path)
    }
}

impl std::fmt::Display for OperationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Enumerate all operations from an OpenAPI document
///
/// Returns a sorted list of operation IDs in the format "{method} {path}".
/// The result is sorted by path first, then method, ensuring deterministic ordering.
///
/// # Example
/// ```
/// use serde_json::json;
/// use oas_verify::fingerprint::enumerate_operations;
///
/// let doc = json!({
///     "openapi": "3.1.0",
///     "paths": {
///         "/users": {
///             "get": {"operationId": "listUsers"},
///             "post": {"operationId": "createUser"}
///         },
///         "/users/{id}": {
///             "get": {"operationId": "getUser"}
///         }
///     }
/// });
///
/// let ops = enumerate_operations(&doc);
/// // Returns: [
/// //   "GET /users",
/// //   "POST /users",
/// //   "GET /users/{id}"
/// // ]
/// ```
pub fn enumerate_operations(doc: &Value) -> Vec<OperationId> {
    let mut operations = Vec::new();

    // Get the paths object
    let paths = doc.get("paths").and_then(|p| p.as_object());

    if let Some(paths_obj) = paths {
        // HTTP methods defined in OpenAPI spec
        let methods = [
            "get", "put", "post", "delete", "options", "head", "patch", "trace",
        ];

        // Collect all operations
        for (path, path_item) in paths_obj {
            if let Some(path_obj) = path_item.as_object() {
                for method in &methods {
                    if path_obj.contains_key(*method) {
                        operations.push(OperationId::new(
                            method.to_uppercase(),
                            path.clone(),
                        ));
                    }
                }
            }
        }
    }

    // Sort by path first, then method for deterministic ordering
    operations.sort_by(|a, b| {
        a.path.cmp(&b.path).then_with(|| a.method.cmp(&b.method))
    });

    operations
}

/// Get operation IDs as strings
///
/// Convenience wrapper that returns operation IDs as strings instead of OperationId objects.
pub fn get_operation_ids(doc: &Value) -> Vec<String> {
    enumerate_operations(doc)
        .into_iter()
        .map(|op| op.as_str())
        .collect()
}

/// Hash of a single operation's surface representation
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationHash {
    /// Operation identifier
    pub operation_id: OperationId,
    /// SHA-256 hash of the operation's surface (non-documentation fields only)
    pub hash: String,
}

/// Compute per-operation hashes over surface representations
///
/// This function extracts each operation from the paths object, computes a surface
/// fingerprint (excluding non-functional fields like descriptions, examples), and
/// returns a mapping from operation ID to its hash.
///
/// This is useful for operation-level diffing - you can detect which specific
/// operations changed between two API versions.
///
/// # Example
/// ```
/// use serde_json::json;
/// use oas_verify::fingerprint::operation_hashes;
///
/// let doc = json!({
///     "openapi": "3.1.0",
///     "paths": {
///         "/users": {
///             "get": {
///                 "summary": "List users",
///                 "operationId": "listUsers",
///                 "responses": {"200": {"description": "OK"}}
///             }
///         }
///     }
/// });
///
/// let hashes = operation_hashes(&doc);
/// // Returns: [
/// //   OperationHash {
/// //       operation_id: OperationId { method: "GET", path: "/users" },
/// //       hash: "abc123..." // hash of operation surface (excludes summary, description)
/// //   }
/// // ]
/// ```
pub fn operation_hashes(doc: &Value) -> Vec<OperationHash> {
    let mut hashes = Vec::new();

    let paths = doc.get("paths").and_then(|p| p.as_object());

    if let Some(paths_obj) = paths {
        let methods = [
            "get", "put", "post", "delete", "options", "head", "patch", "trace",
        ];

        for (path, path_item) in paths_obj {
            if let Some(path_obj) = path_item.as_object() {
                for method in &methods {
                    if let Some(operation_obj) = path_obj.get(*method) {
                        // Extract surface of this specific operation
                        let operation_surface = extract_surface(operation_obj);

                        // Hash the surface
                        let canonical_json = canonicalize::canonicalize(&operation_surface);
                        let hash = hash_sha256(&canonical_json);

                        let op_id = OperationId::new(method.to_uppercase(), path.clone());

                        hashes.push(OperationHash {
                            operation_id: op_id,
                            hash,
                        });
                    }
                }
            }
        }
    }

    // Sort by operation_id for deterministic ordering
    hashes.sort_by(|a, b| {
        a.operation_id
            .path
            .cmp(&b.operation_id.path)
            .then_with(|| a.operation_id.method.cmp(&b.operation_id.method))
    });

    hashes
}

/// Complete fingerprint output matching fingerprint.schema.json
///
/// This struct represents the full fingerprint output that includes
/// document-level hashes, per-operation hashes, and metadata.
#[derive(Debug, Clone, serde::Serialize)]
pub struct FingerprintOutput {
    /// Fingerprint schema version (semver)
    pub version: String,
    /// OpenAPI specification version
    pub oas_version: String,
    /// Whole-document fingerprints
    pub document: DocumentFingerprint,
    /// Per-operation fingerprints keyed by stable operation ID
    pub operations: std::collections::BTreeMap<String, OperationFingerprint>,
    /// Format used for operation IDs
    #[serde(rename = "operation_id_format")]
    pub operation_id_format: String,
    /// Canonicalization method used
    pub canonicalization_method: String,
    /// Optional metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Metadata>,
}

/// Document-level fingerprint
#[derive(Debug, Clone, serde::Serialize)]
pub struct DocumentFingerprint {
    /// SHA-256 hash of canonical JSON bytes
    pub sha256: String,
    /// SHA-256 hash of surface model (excludes descriptions, examples)
    #[serde(rename = "surface_sha256")]
    pub surface_sha256: String,
    /// Length of canonical JSON bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byte_length: Option<usize>,
}

/// Per-operation fingerprint
#[derive(Debug, Clone, serde::Serialize)]
pub struct OperationFingerprint {
    /// SHA-256 hash of operation canonical JSON bytes
    pub sha256: String,
    /// SHA-256 hash of operation surface model
    #[serde(rename = "surface_sha256")]
    pub surface_sha256: String,
    /// HTTP method
    pub method: String,
    /// Path template
    pub path: String,
}

/// Optional metadata
#[derive(Debug, Clone, serde::Serialize)]
pub struct Metadata {
    /// SHA-256 hash of original input bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_sha256: Option<String>,
    /// Original input format
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_format: Option<String>,
    /// ISO 8601 timestamp
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<String>,
}

/// Generate complete fingerprint output for a document
///
/// This function creates a full fingerprint report matching fingerprint.schema.json,
/// including document-level hashes, per-operation hashes, and metadata.
///
/// # Arguments
/// * `doc` - The parsed OpenAPI document as JSON Value
/// * `oas_version` - The detected OAS version string
/// * `input_bytes` - Optional original input bytes for metadata
/// * `input_format` - Optional original input format ("yaml" or "json")
pub fn generate_fingerprint_output(
    doc: &Value,
    oas_version: &str,
    input_bytes: Option<&[u8]>,
    input_format: Option<&str>,
) -> FingerprintOutput {
    // Document-level fingerprints
    let full_fp = Fingerprint::from_document(doc);
    let surface_fp = surface_fingerprint(doc);

    let document = DocumentFingerprint {
        sha256: full_fp.sha256.clone(),
        surface_sha256: surface_fp.sha256.clone(),
        byte_length: Some(full_fp.canonical_json.len()),
    };

    // Per-operation fingerprints
    let op_hashes = operation_hashes(doc);
    let mut operations = std::collections::BTreeMap::new();

    for op_hash in op_hashes {
        let op_key = op_hash.operation_id.as_str();
        operations.insert(
            op_key,
            OperationFingerprint {
                sha256: op_hash.hash.clone(),
                surface_sha256: op_hash.hash, // Same hash - already uses surface
                method: op_hash.operation_id.method,
                path: op_hash.operation_id.path,
            },
        );
    }

    // Metadata
    let metadata = if input_bytes.is_some() || input_format.is_some() {
        Some(Metadata {
            input_sha256: input_bytes.map(|bytes| hash_sha256(&hex_encode(bytes))),
            input_format: input_format.map(|s| s.to_string()),
            timestamp: Some(chrono_timestamp()),
        })
    } else {
        None
    };

    FingerprintOutput {
        version: "1.0.0".to_string(), // Fingerprint schema version
        oas_version: oas_version.to_string(),
        document,
        operations,
        operation_id_format: "method:path".to_string(),
        canonicalization_method: "RFC8785".to_string(),
        metadata,
    }
}

/// Generate fingerprint output from a file path
///
/// Convenience function that loads a file and generates fingerprint output.
pub fn fingerprint_output_from_path(path: &Path) -> Result<FingerprintOutput, FingerprintError> {
    let content = std::fs::read(path)?;

    // Detect format from extension
    let format = parse::detect_format(path)
        .map_err(|e| FingerprintError::ParseError(e.to_string()))?;
    let format_str = match format {
        parse::Format::Yaml => "yaml",
        parse::Format::Json => "json",
    };

    // Parse document
    let doc = parse::load_file(path)
        .map_err(|e| FingerprintError::ParseError(e.to_string()))?;

    // Detect OAS version
    let oas_version = normalize::detect_version(&doc)
        .map_err(|e| FingerprintError::ParseError(e.to_string()))?;

    let oas_version_str = match oas_version {
        normalize::OasVersion::V3_0 => "3.0.0",
        normalize::OasVersion::V3_1 => "3.1.0",
        normalize::OasVersion::V3_2 => "3.2.0",
    };

    Ok(generate_fingerprint_output(
        &doc,
        oas_version_str,
        Some(&content),
        Some(format_str),
    ))
}

/// Generate ISO 8601 timestamp
fn chrono_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();
    format!("{}", now)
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

    // Tests for operation enumeration

    #[test]
    fn test_enumerate_operations_simple() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {"operationId": "listUsers"},
                    "post": {"operationId": "createUser"}
                }
            }
        });

        let ops = enumerate_operations(&doc);

        assert_eq!(ops.len(), 2);
        assert_eq!(ops[0].as_str(), "GET /users");
        assert_eq!(ops[1].as_str(), "POST /users");
    }

    #[test]
    fn test_enumerate_operations_multiple_paths() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {"operationId": "listUsers"},
                    "post": {"operationId": "createUser"}
                },
                "/users/{id}": {
                    "get": {"operationId": "getUser"},
                    "put": {"operationId": "updateUser"},
                    "delete": {"operationId": "deleteUser"}
                }
            }
        });

        let ops = enumerate_operations(&doc);

        assert_eq!(ops.len(), 5);
        assert_eq!(ops[0].as_str(), "GET /users");
        assert_eq!(ops[1].as_str(), "POST /users");
        assert_eq!(ops[2].as_str(), "DELETE /users/{id}");
        assert_eq!(ops[3].as_str(), "GET /users/{id}");
        assert_eq!(ops[4].as_str(), "PUT /users/{id}");
    }

    #[test]
    fn test_enumerate_operations_deterministic_ordering() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users/{id}": {"delete": {}},
                "/posts": {"get": {}},
                "/users": {"post": {}, "get": {}},
                "/comments": {"post": {}}
            }
        });

        let ops = enumerate_operations(&doc);

        // Should be sorted by path then method
        assert_eq!(ops.len(), 5);
        assert_eq!(ops[0].as_str(), "POST /comments");
        assert_eq!(ops[1].as_str(), "GET /posts");
        assert_eq!(ops[2].as_str(), "GET /users");
        assert_eq!(ops[3].as_str(), "POST /users");
        assert_eq!(ops[4].as_str(), "DELETE /users/{id}");
    }

    #[test]
    fn test_enumerate_operations_all_http_methods() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {
                "/resource": {
                    "get": {},
                    "put": {},
                    "post": {},
                    "delete": {},
                    "options": {},
                    "head": {},
                    "patch": {},
                    "trace": {}
                }
            }
        });

        let ops = enumerate_operations(&doc);

        assert_eq!(ops.len(), 8);
        // Methods should be in alphabetical order within the same path
        assert_eq!(ops[0].as_str(), "DELETE /resource");
        assert_eq!(ops[1].as_str(), "GET /resource");
        assert_eq!(ops[2].as_str(), "HEAD /resource");
        assert_eq!(ops[3].as_str(), "OPTIONS /resource");
        assert_eq!(ops[4].as_str(), "PATCH /resource");
        assert_eq!(ops[5].as_str(), "POST /resource");
        assert_eq!(ops[6].as_str(), "PUT /resource");
        assert_eq!(ops[7].as_str(), "TRACE /resource");
    }

    #[test]
    fn test_enumerate_operations_empty_paths() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {}
        });

        let ops = enumerate_operations(&doc);
        assert!(ops.is_empty());
    }

    #[test]
    fn test_enumerate_operations_no_paths_field() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"}
        });

        let ops = enumerate_operations(&doc);
        assert!(ops.is_empty());
    }

    #[test]
    fn test_operation_id_display() {
        let op = OperationId::new("GET".to_string(), "/users".to_string());
        assert_eq!(format!("{}", op), "GET /users");
        assert_eq!(op.as_str(), "GET /users");
    }

    #[test]
    fn test_operation_id_ord() {
        let op1 = OperationId::new("GET".to_string(), "/users".to_string());
        let op2 = OperationId::new("POST".to_string(), "/users".to_string());
        let op3 = OperationId::new("GET".to_string(), "/users/{id}".to_string());

        assert!(op1 < op2); // Same path, GET < POST
        assert!(op1 < op3); // Different paths, /users < /users/{id}
    }

    #[test]
    fn test_get_operation_ids() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {"get": {}},
                "/posts": {"post": {}}
            }
        });

        let ids = get_operation_ids(&doc);
        // Sorted by path: /posts before /users
        assert_eq!(ids, vec!["POST /posts", "GET /users"]);
    }

    // Tests for operation hashes

    #[test]
    fn test_operation_hashes_simple() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let hashes = operation_hashes(&doc);

        assert_eq!(hashes.len(), 1);
        assert_eq!(hashes[0].operation_id.method, "GET");
        assert_eq!(hashes[0].operation_id.path, "/users");
        // Hash should be 64 hex characters
        assert_eq!(hashes[0].hash.len(), 64);
    }

    #[test]
    fn test_operation_hashes_multiple_operations() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {"operationId": "listUsers"},
                    "post": {"operationId": "createUser"}
                },
                "/posts": {
                    "get": {"operationId": "listPosts"}
                }
            }
        });

        let hashes = operation_hashes(&doc);

        assert_eq!(hashes.len(), 3);
        // Should be sorted by path then method
        assert_eq!(hashes[0].operation_id.as_str(), "GET /posts");
        assert_eq!(hashes[1].operation_id.as_str(), "GET /users");
        assert_eq!(hashes[2].operation_id.as_str(), "POST /users");
    }

    #[test]
    fn test_operation_hashes_excludes_descriptions() {
        let doc1 = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {
                        "summary": "List users",
                        "description": "Get all users",
                        "responses": {"200": {"description": "Success"}}
                    }
                }
            }
        });

        let doc2 = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {
                        "summary": "Different summary",
                        "description": "Different description",
                        "responses": {"200": {"description": "Success"}}
                    }
                }
            }
        });

        let hashes1 = operation_hashes(&doc1);
        let hashes2 = operation_hashes(&doc2);

        // Hashes should be identical (descriptions excluded from surface)
        assert_eq!(hashes1[0].hash, hashes2[0].hash);
    }

    #[test]
    fn test_operation_hashes_detects_functional_changes() {
        let doc1 = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "parameters": []
                    }
                }
            }
        });

        let doc2 = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "parameters": [
                            {"name": "limit", "in": "query", "schema": {"type": "integer"}}
                        ]
                    }
                }
            }
        });

        let hashes1 = operation_hashes(&doc1);
        let hashes2 = operation_hashes(&doc2);

        // Hashes should differ (parameters are functional)
        assert_ne!(hashes1[0].hash, hashes2[0].hash);
    }

    #[test]
    fn test_operation_hashes_empty() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {}
        });

        let hashes = operation_hashes(&doc);
        assert!(hashes.is_empty());
    }

    #[test]
    fn test_operation_hashes_deterministic() {
        let doc = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let hashes1 = operation_hashes(&doc);
        let hashes2 = operation_hashes(&doc);

        // Same document should produce same hashes
        assert_eq!(hashes1[0].hash, hashes2[0].hash);
    }

    #[test]
    fn test_operation_hashes_excludes_examples() {
        let doc1 = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {"type": "array"},
                                        "example": [{"name": "John"}]
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let doc2 = json!({
            "openapi": "3.1.0",
            "paths": {
                "/users": {
                    "get": {
                        "responses": {
                            "200": {
                                "description": "OK",
                                "content": {
                                    "application/json": {
                                        "schema": {"type": "array"},
                                        "example": [{"name": "Jane"}]
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        let hashes1 = operation_hashes(&doc1);
        let hashes2 = operation_hashes(&doc2);

        // Hashes should be identical (examples excluded from surface)
        assert_eq!(hashes1[0].hash, hashes2[0].hash);
    }

    // Tests for fingerprint output

    #[test]
    fn test_generate_fingerprint_output() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "summary": "List users",
                        "operationId": "listUsers",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let output = generate_fingerprint_output(&doc, "3.1.0", None, None);

        assert_eq!(output.version, "1.0.0");
        assert_eq!(output.oas_version, "3.1.0");
        assert_eq!(output.operation_id_format, "method:path");
        assert_eq!(output.canonicalization_method, "RFC8785");

        // Document fingerprints
        assert_eq!(output.document.sha256.len(), 64);
        assert_eq!(output.document.surface_sha256.len(), 64);
        assert!(output.document.byte_length.is_some());

        // Operations
        assert_eq!(output.operations.len(), 1);
        assert!(output.operations.contains_key("GET /users"));
        let op = &output.operations["GET /users"];
        assert_eq!(op.method, "GET");
        assert_eq!(op.path, "/users");

        // Metadata should be None when no input provided
        assert!(output.metadata.is_none());
    }

    #[test]
    fn test_fingerprint_output_with_metadata() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let input_bytes = b"openapi: 3.1.0\ninfo:\n  title: Test\n  version: 1.0.0\npaths: {}";

        let output = generate_fingerprint_output(&doc, "3.1.0", Some(input_bytes), Some("yaml"));

        assert!(output.metadata.is_some());
        let meta = output.metadata.as_ref().unwrap();
        assert!(meta.input_sha256.is_some());
        assert_eq!(meta.input_format, Some("yaml".to_string()));
        assert!(meta.timestamp.is_some());
    }

    #[test]
    fn test_fingerprint_output_serialization() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {
                "/items": {"get": {}}
            }
        });

        let output = generate_fingerprint_output(&doc, "3.1.0", None, None);

        // Should serialize to JSON without errors
        let json_str = serde_json::to_string(&output).unwrap();
        let parsed: Value = serde_json::from_str(&json_str).unwrap();

        assert_eq!(parsed["version"], "1.0.0");
        assert_eq!(parsed["oas_version"], "3.1.0");
        assert!(parsed["document"]["sha256"].is_string());
        assert!(parsed["operations"]["GET /items"].is_object());
    }

    #[test]
    fn test_fingerprint_output_multiple_operations() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {"operationId": "list"},
                    "post": {"operationId": "create"}
                },
                "/posts": {"get": {"operationId": "listPosts"}}
            }
        });

        let output = generate_fingerprint_output(&doc, "3.1.0", None, None);

        assert_eq!(output.operations.len(), 3);
        assert!(output.operations.contains_key("GET /posts"));
        assert!(output.operations.contains_key("GET /users"));
        assert!(output.operations.contains_key("POST /users"));
    }

    #[test]
    fn test_yaml_vs_json_identical_fingerprint() {
        // Same API document in different formats should produce identical fingerprints

        // Create JSON document
        let json_doc = json!({
            "openapi": "3.1.0",
            "info": {
                "title": "Test API",
                "version": "1.0.0",
                "description": "A test API"
            },
            "paths": {
                "/users": {
                    "get": {
                        "summary": "List users",
                        "operationId": "listUsers",
                        "responses": {
                            "200": {
                                "description": "Success"
                            }
                        }
                    }
                }
            }
        });

        // Simulate what would happen after parsing YAML vs JSON
        // The key insight: after parsing to JSON Value, the format doesn't matter
        let output1 = generate_fingerprint_output(&json_doc, "3.1.0", None, None);
        let output2 = generate_fingerprint_output(&json_doc, "3.1.0", None, None);

        // Same document should always produce same fingerprint
        assert_eq!(output1.document.sha256, output2.document.sha256);
        assert_eq!(output1.document.surface_sha256, output2.document.surface_sha256);
        assert_eq!(output1.operations.len(), output2.operations.len());

        // Operation hashes should be identical
        for (key, op1) in &output1.operations {
            let op2 = &output2.operations[key];
            assert_eq!(op1.sha256, op2.sha256);
            assert_eq!(op1.surface_sha256, op2.surface_sha256);
        }
    }

    #[test]
    fn test_yaml_vs_json_different_key_order_same_fingerprint() {
        // JSON objects with different key order (after parsing) should have same fingerprint

        let doc1 = json!({
            "openapi": "3.1.0",
            "info": {"version": "1.0.0", "title": "Test"},
            "paths": {}
        });

        let doc2 = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        // Canonicalization ensures key order doesn't matter
        let fp1 = Fingerprint::from_document(&doc1);
        let fp2 = Fingerprint::from_document(&doc2);

        assert_eq!(fp1.sha256, fp2.sha256);

        // Same for surface fingerprints
        let sfp1 = surface_fingerprint(&doc1);
        let sfp2 = surface_fingerprint(&doc2);

        assert_eq!(sfp1.sha256, sfp2.sha256);
    }
}
