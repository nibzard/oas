//! Normalization module - version detection and document normalization

use serde_json::Value;
use std::str::FromStr;
use thiserror::Error;

/// Detected OAS version
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OasVersion {
    V3_0,
    V3_1,
    V3_2,
}

impl FromStr for OasVersion {
    type Err = ParseVersionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();

        // Handle "3.1.0", "3.1", "3.1.1", etc.
        if s.starts_with("3.2") {
            return Ok(OasVersion::V3_2);
        }
        if s.starts_with("3.1") {
            return Ok(OasVersion::V3_1);
        }
        if s.starts_with("3.0") {
            return Ok(OasVersion::V3_0);
        }

        Err(ParseVersionError::UnknownVersion(s.to_string()))
    }
}

impl OasVersion {

    /// Get version as string
    pub fn as_str(&self) -> &'static str {
        match self {
            OasVersion::V3_0 => "3.0",
            OasVersion::V3_1 => "3.1",
            OasVersion::V3_2 => "3.2",
        }
    }
}

/// Error parsing version
#[derive(Debug, Error)]
pub enum ParseVersionError {
    #[error("Missing 'openapi' field in document root")]
    MissingOpenApiField,

    #[error("'openapi' field is not a string")]
    InvalidFieldType,

    #[error("Unknown OAS version: {0}")]
    UnknownVersion(String),
}

/// Detect OAS version from the parsed document
pub fn detect_version(doc: &Value) -> Result<OasVersion, ParseVersionError> {
    let root = doc.as_object()
        .ok_or(ParseVersionError::MissingOpenApiField)?;

    let openapi_value = root.get("openapi")
        .ok_or(ParseVersionError::MissingOpenApiField)?;

    let version_str = openapi_value.as_str()
        .ok_or(ParseVersionError::InvalidFieldType)?;

    OasVersion::from_str(version_str)
}

/// Detect OAS version from a file path (loads and parses the file)
pub fn detect_version_from_path(path: &std::path::Path) -> Result<OasVersion, ParseVersionError> {
    let doc = crate::parse::load_file(path)
        .map_err(|_| ParseVersionError::InvalidFieldType)?;
    detect_version(&doc)
}

/// Normalize an OpenAPI document while preserving all fields
///
/// This function performs a lossless normalization pass that:
/// 1. Preserves all x- extension fields at any level
/// 2. Preserves all unknown/non-standard fields (not in OAS spec)
/// 3. Preserves all standard OAS fields
/// 4. Returns the normalized document with all fields intact
///
/// Per the OpenAPI specification:
/// - Extension fields are prefixed with "x-" and allowed at any level
/// - Extension fields MUST be preserved by tools
/// - Unknown fields (typos, future spec additions, vendor extensions) should also be preserved
pub fn normalize_document(doc: &Value) -> Value {
    normalize_value(doc, "#")
}

/// Recursive normalization helper
fn normalize_value(value: &Value, pointer: &str) -> Value {
    match value {
        Value::Object(obj) => {
            let mut normalized = serde_json::Map::new();

            // Process all fields, preserving x- extensions
            for (key, val) in obj {
                let new_pointer = format!("{}/{}", pointer, escape_json_pointer(key));
                let normalized_val = normalize_value(val, &new_pointer);
                normalized.insert(key.clone(), normalized_val);
            }

            Value::Object(normalized)
        }
        Value::Array(arr) => {
            let normalized: Vec<Value> = arr
                .iter()
                .enumerate()
                .map(|(idx, val)| {
                    let new_pointer = format!("{}/{}", pointer, idx);
                    normalize_value(val, &new_pointer)
                })
                .collect();
            Value::Array(normalized)
        }
        // Scalars are already normalized
        Value::Null => Value::Null,
        Value::Bool(b) => Value::Bool(*b),
        Value::Number(n) => Value::Number(n.clone()),
        Value::String(s) => Value::String(s.clone()),
    }
}

/// Escape a key for JSON Pointer usage
fn escape_json_pointer(s: &str) -> String {
    s.replace('~', "~0").replace('/', "~1")
}

/// Count extension fields (x-*) in a document
pub fn count_extension_fields(doc: &Value) -> usize {
    count_extensions_in_value(doc)
}

/// Recursive helper to count extension fields
fn count_extensions_in_value(value: &Value) -> usize {
    match value {
        Value::Object(obj) => {
            let direct_extensions = obj.keys().filter(|k| k.starts_with("x-")).count();
            let nested_extensions: usize = obj.values()
                .map(count_extensions_in_value)
                .sum();
            direct_extensions + nested_extensions
        }
        Value::Array(arr) => {
            arr.iter()
                .map(count_extensions_in_value)
                .sum()
        }
        _ => 0,
    }
}

/// Check if a key is an extension field
pub fn is_extension_field(key: &str) -> bool {
    key.starts_with("x-")
}

/// Get all extension field names from an object
pub fn get_extension_fields(obj: &serde_json::Map<String, Value>) -> Vec<&str> {
    obj.keys()
        .filter(|k| k.starts_with("x-"))
        .map(|s| s.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_detect_version_3_1() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let version = detect_version(&doc).unwrap();
        assert_eq!(version, OasVersion::V3_1);
    }

    #[test]
    fn test_detect_version_3_0() {
        let doc = json!({
            "openapi": "3.0.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let version = detect_version(&doc).unwrap();
        assert_eq!(version, OasVersion::V3_0);
    }

    #[test]
    fn test_detect_version_3_2() {
        let doc = json!({
            "openapi": "3.2.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let version = detect_version(&doc).unwrap();
        assert_eq!(version, OasVersion::V3_2);
    }

    #[test]
    fn test_detect_version_missing_field() {
        let doc = json!({
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let result = detect_version(&doc);
        assert!(matches!(result, Err(ParseVersionError::MissingOpenApiField)));
    }

    #[test]
    fn test_detect_version_invalid_type() {
        let doc = json!({
            "openapi": 123,
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let result = detect_version(&doc);
        assert!(matches!(result, Err(ParseVersionError::InvalidFieldType)));
    }

    #[test]
    fn test_detect_version_unknown() {
        let doc = json!({
            "openapi": "2.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {}
        });

        let result = detect_version(&doc);
        assert!(matches!(result, Err(ParseVersionError::UnknownVersion(_))));
    }

    #[test]
    fn test_oas_version_from_str() {
        assert_eq!(OasVersion::from_str("3.0.0").unwrap(), OasVersion::V3_0);
        assert_eq!(OasVersion::from_str("3.0.1").unwrap(), OasVersion::V3_0);
        assert_eq!(OasVersion::from_str("3.1.0").unwrap(), OasVersion::V3_1);
        assert_eq!(OasVersion::from_str("3.1.1").unwrap(), OasVersion::V3_1);
        assert_eq!(OasVersion::from_str("3.2.0").unwrap(), OasVersion::V3_2);
        assert!(OasVersion::from_str("2.0").is_err());
    }

    #[test]
    fn test_oas_version_as_str() {
        assert_eq!(OasVersion::V3_0.as_str(), "3.0");
        assert_eq!(OasVersion::V3_1.as_str(), "3.1");
        assert_eq!(OasVersion::V3_2.as_str(), "3.2");
    }

    #[test]
    fn test_normalize_preserves_root_extensions() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "x-vendor-extension": "preserved",
            "x-another": {"nested": "value"}
        });

        let normalized = normalize_document(&doc);

        assert_eq!(normalized["x-vendor-extension"], "preserved");
        assert_eq!(normalized["x-another"]["nested"], "value");
    }

    #[test]
    fn test_normalize_preserves_nested_extensions() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {
                "title": "Test",
                "version": "1.0.0",
                "x-info-custom": "value1"
            },
            "paths": {
                "/users": {
                    "x-path-custom": "value2",
                    "get": {
                        "x-operation-custom": "value3",
                        "responses": {
                            "200": {
                                "x-response-custom": "value4"
                            }
                        }
                    }
                }
            }
        });

        let normalized = normalize_document(&doc);

        assert_eq!(normalized["info"]["x-info-custom"], "value1");
        assert_eq!(normalized["paths"]["/users"]["x-path-custom"], "value2");
        assert_eq!(normalized["paths"]["/users"]["get"]["x-operation-custom"], "value3");
        assert_eq!(normalized["paths"]["/users"]["get"]["responses"]["200"]["x-response-custom"], "value4");
    }

    #[test]
    fn test_normalize_preserves_schema_extensions() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "components": {
                "schemas": {
                    "User": {
                        "type": "object",
                        "properties": {
                            "name": {
                                "type": "string",
                                "x-field-annotation": "custom metadata"
                            }
                        },
                        "x-schema-extension": true
                    }
                }
            }
        });

        let normalized = normalize_document(&doc);

        assert_eq!(normalized["components"]["schemas"]["User"]["x-schema-extension"], true);
        assert_eq!(normalized["components"]["schemas"]["User"]["properties"]["name"]["x-field-annotation"], "custom metadata");
    }

    #[test]
    fn test_count_extension_fields() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "x-root-ext": "1",
            "x-root-ext2": "2",
            "paths": {
                "/users": {
                    "x-path-ext": "3"
                }
            }
        });

        let count = count_extension_fields(&doc);
        assert_eq!(count, 3);
    }

    #[test]
    fn test_count_extension_fields_nested() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "x-ext1": {"nested": {"x-ext2": "value"}}
        });

        let count = count_extension_fields(&doc);
        assert_eq!(count, 2);
    }

    #[test]
    fn test_is_extension_field() {
        assert!(is_extension_field("x-custom"));
        assert!(is_extension_field("x-vendor-data"));
        assert!(!is_extension_field("info"));
        assert!(!is_extension_field("paths"));
        assert!(!is_extension_field("custom")); // no x- prefix
        assert!(!is_extension_field("X-custom")); // case sensitive
    }

    #[test]
    fn test_get_extension_fields() {
        let mut obj = serde_json::Map::new();
        obj.insert("title".to_string(), json!("Test"));
        obj.insert("x-custom".to_string(), json!("value1"));
        obj.insert("x-vendor".to_string(), json!("value2"));
        obj.insert("version".to_string(), json!("1.0.0"));

        let extensions = get_extension_fields(&obj);
        assert_eq!(extensions.len(), 2);
        assert!(extensions.contains(&"x-custom"));
        assert!(extensions.contains(&"x-vendor"));
    }

    #[test]
    fn test_normalize_preserves_all_fields() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {},
            "components": {},
            "x-custom": "value"
        });

        let normalized = normalize_document(&doc);

        // All standard fields preserved
        assert_eq!(normalized["openapi"], "3.1.0");
        assert_eq!(normalized["info"]["title"], "Test");
        assert!(normalized["paths"].as_object().unwrap().is_empty());
        assert!(normalized["components"].as_object().unwrap().is_empty());

        // Extension preserved
        assert_eq!(normalized["x-custom"], "value");
    }

    #[test]
    fn test_normalize_preserves_unknown_fields() {
        // Test that unknown/non-standard fields are preserved
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {},
            "unknown-field": "should-be-preserved",
            "another-unknown": {"nested": "value"},
            "typoField": "also-preserved"
        });

        let normalized = normalize_document(&doc);

        // Unknown fields preserved
        assert_eq!(normalized["unknown-field"], "should-be-preserved");
        assert_eq!(normalized["another-unknown"]["nested"], "value");
        assert_eq!(normalized["typoField"], "also-preserved");
    }

    #[test]
    fn test_normalize_preserves_unknown_nested_fields() {
        // Test unknown fields at nested levels
        let doc = json!({
            "openapi": "3.1.0",
            "info": {
                "title": "Test",
                "version": "1.0.0",
                "unknown-info-field": "preserved"
            },
            "paths": {
                "/users": {
                    "unknown-path-field": "preserved",
                    "get": {
                        "summary": "Get users",
                        "unknown-op-field": "preserved"
                    }
                }
            }
        });

        let normalized = normalize_document(&doc);

        assert_eq!(normalized["info"]["unknown-info-field"], "preserved");
        assert_eq!(normalized["paths"]["/users"]["unknown-path-field"], "preserved");
        assert_eq!(normalized["paths"]["/users"]["get"]["unknown-op-field"], "preserved");
    }

    #[test]
    fn test_normalize_mixed_standard_unknown_extensions() {
        // Test that standard, unknown, and x- fields coexist
        let doc = json!({
            "openapi": "3.1.0",
            "info": {
                "title": "Test",
                "version": "1.0.0",
                "x-vendor": "ext1",
                "unknown1": "val1"
            },
            "x-root-ext": "ext2",
            "unknown-root": "val2",
            "paths": {}
        });

        let normalized = normalize_document(&doc);

        // Standard fields
        assert_eq!(normalized["info"]["title"], "Test");

        // Extension fields (x-)
        assert_eq!(normalized["info"]["x-vendor"], "ext1");
        assert_eq!(normalized["x-root-ext"], "ext2");

        // Unknown fields
        assert_eq!(normalized["info"]["unknown1"], "val1");
        assert_eq!(normalized["unknown-root"], "val2");
    }
}
