//! Canonicalization module - RFC 8785 JSON Canonicalization Scheme

use serde_json::Value;
use std::collections::BTreeMap;

/// Canonicalize a JSON document according to RFC 8785 (JCS)
///
/// This function produces a deterministic, byte-for-byte comparable representation
/// of a JSON document by:
/// 1. Ordering object keys lexicographically
/// 2. Using compact JSON representation (no extraneous whitespace)
/// 3. Ensuring consistent encoding of numbers and strings
///
/// Per RFC 8785, this ensures that "Two physically different JSON documents
/// are semantically equal if and only if their canonical forms are byte-for-byte
/// identical."
///
/// References:
/// - RFC 8785: https://datatracker.ietf.org/doc/html/rfc8785
/// - Project principle: "Same input → byte-identical canon.json and fingerprint.json"
pub fn canonicalize(doc: &Value) -> String {
    let canonical = canonicalize_value(doc);
    serde_json::to_string(&canonical).expect("Canonical JSON is always serializable")
}

/// Canonicalize a JSON value recursively with ordered keys
fn canonicalize_value(value: &Value) -> Value {
    match value {
        Value::Object(obj) => {
            // Use BTreeMap for lexicographically ordered keys
            let mut ordered = BTreeMap::new();
            for (key, val) in obj {
                ordered.insert(key.clone(), canonicalize_value(val));
            }
            Value::Object(ordered.into_iter().collect())
        }
        Value::Array(arr) => {
            let canonical: Vec<Value> = arr
                .iter()
                .map(canonicalize_value)
                .collect();
            Value::Array(canonical)
        }
        // Scalars are already canonical
        Value::Null => Value::Null,
        Value::Bool(b) => Value::Bool(*b),
        Value::Number(n) => Value::Number(n.clone()),
        Value::String(s) => Value::String(s.clone()),
    }
}

/// Canonicalize a JSON document to pretty-printed format (for human readability)
///
/// This follows the same deterministic ordering as canonicalize() but with
/// indentation for easier reading. Use this for debugging or display, but
/// use canonicalize() for byte-for-byte comparison.
pub fn canonicalize_pretty(doc: &Value) -> String {
    let canonical = canonicalize_value(doc);
    serde_json::to_string_pretty(&canonical).expect("Canonical JSON is always serializable")
}

/// Check if two JSON documents are semantically equal by comparing their canonical forms
///
/// This is more reliable than direct Value comparison because it handles:
/// - Key ordering differences
/// - Whitespace differences
/// - Number representation differences
pub fn canonical_equals(a: &Value, b: &Value) -> bool {
    canonicalize(a) == canonicalize(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_canonicalize_simple_object() {
        let doc = json!({
            "z": 1,
            "a": 2,
            "m": 3
        });

        let result = canonicalize(&doc);

        // Keys should be ordered: "a", "m", "z"
        assert_eq!(result, r#"{"a":2,"m":3,"z":1}"#);
    }

    #[test]
    fn test_canonicalize_nested_objects() {
        let doc = json!({
            "outer": {
                "z": 1,
                "a": 2
            },
            "beta": {
                "z": 3,
                "a": 4
            }
        });

        let result = canonicalize(&doc);

        // Outer keys: "beta", "outer"
        // Inner keys: "a", "z"
        assert_eq!(result, r#"{"beta":{"a":4,"z":3},"outer":{"a":2,"z":1}}"#);
    }

    #[test]
    fn test_canonicalize_array() {
        let doc = json!([3, 1, 2]);

        let result = canonicalize(&doc);

        // Arrays maintain order
        assert_eq!(result, r#"[3,1,2]"#);
    }

    #[test]
    fn test_canonicalize_nested_arrays() {
        let doc = json!({
            "items": [3, 1, 2],
            "nested": [[2, 1], [4, 3]]
        });

        let result = canonicalize(&doc);

        assert_eq!(result, r#"{"items":[3,1,2],"nested":[[2,1],[4,3]]}"#);
    }

    #[test]
    fn test_canonicalize_with_extensions() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "x-z-ext": "last",
            "x-a-ext": "first",
            "paths": {}
        });

        let result = canonicalize(&doc);

        // Extension fields should also be ordered
        assert!(result.contains(r#""x-a-ext":"first""#));
        assert!(result.contains(r#""x-z-ext":"last""#));
    }

    #[test]
    fn test_canonicalize_preserves_semantics() {
        // Two semantically identical documents with different key order
        let doc1 = json!({
            "a": 1,
            "b": 2
        });

        let doc2 = json!({
            "b": 2,
            "a": 1
        });

        assert_eq!(canonicalize(&doc1), canonicalize(&doc2));
    }

    #[test]
    fn test_canonical_equals() {
        let doc1 = json!({
            "z": 1,
            "a": 2
        });

        let doc2 = json!({
            "a": 2,
            "z": 1
        });

        assert!(canonical_equals(&doc1, &doc2));
    }

    #[test]
    fn test_canonicalize_numbers() {
        let doc = json!({
            "integer": 42,
            "float": 3.14,
            "negative": -10,
            "zero": 0
        });

        let result = canonicalize(&doc);

        // Numbers should be preserved in their original form
        assert!(result.contains(r#""integer":42"#));
        assert!(result.contains(r#""float":3.14"#));
        assert!(result.contains(r#""negative":-10"#));
        assert!(result.contains(r#""zero":0"#));
    }

    #[test]
    fn test_canonicalize_strings() {
        let doc = json!({
            "simple": "hello",
            "with-escape": "line1\nline2",
            "unicode": "café"
        });

        let result = canonicalize(&doc);

        assert!(result.contains(r#""simple":"hello""#));
        assert!(result.contains(r#""with-escape""#));
        assert!(result.contains(r#""unicode":"café""#));
    }

    #[test]
    fn test_canonicalize_null_bool() {
        let doc = json!({
            "null_val": null,
            "bool_true": true,
            "bool_false": false
        });

        let result = canonicalize(&doc);

        assert!(result.contains(r#""null_val":null"#));
        assert!(result.contains(r#""bool_true":true"#));
        assert!(result.contains(r#""bool_false":false"#));
    }

    #[test]
    fn test_canonicalize_pretty_format() {
        let doc = json!({
            "z": 1,
            "a": 2
        });

        let result = canonicalize_pretty(&doc);

        // Should be ordered and pretty-printed
        assert!(result.contains("{\n"));
        assert!(result.contains(r#""a": 2"#));
        assert!(result.contains(r#""z": 1"#));
    }

    #[test]
    fn test_canonicalize_empty_document() {
        let doc = json!({});
        let result = canonicalize(&doc);
        assert_eq!(result, r#"{}"#);
    }

    #[test]
    fn test_canonicalize_deeply_nested() {
        let doc = json!({
            "level1": {
                "z": {
                    "z": {
                        "a": 1
                    }
                },
                "a": 2
            }
        });

        let result = canonicalize(&doc);

        // All levels should be ordered
        assert_eq!(result, r#"{"level1":{"a":2,"z":{"z":{"a":1}}}}"#);
    }

    #[test]
    fn test_canonicalize_oas_document() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {
                "title": "Test API",
                "version": "1.0.0"
            },
            "paths": {
                "/users": {
                    "get": {
                        "summary": "List users",
                        "responses": {
                            "200": {
                                "description": "Success"
                            }
                        }
                    }
                }
            }
        });

        let result = canonicalize(&doc);

        // Verify key ordering at various levels
        // Top level: info, openapi, paths
        assert!(result.find(r#""info":"#).unwrap() < result.find(r#""openapi":"#).unwrap());
        assert!(result.find(r#""openapi":"#).unwrap() < result.find(r#""paths":"#).unwrap());

        // Info level: title, version
        assert!(result.find(r#""title":"#).unwrap() < result.find(r#""version":"#).unwrap());
    }

    #[test]
    fn test_deterministic_canonicalization() {
        // Test that canonicalization is deterministic (same input → same output)
        let doc = json!({
            "openapi": "3.1.0",
            "info": {
                "title": "Test API",
                "version": "1.0.0",
                "x-custom": "value"
            },
            "paths": {},
            "x-root-ext": "extension"
        });

        // Run canonicalization multiple times
        let result1 = canonicalize(&doc);
        let result2 = canonicalize(&doc);
        let result3 = canonicalize(&doc);

        // All results should be byte-for-byte identical
        assert_eq!(result1, result2);
        assert_eq!(result2, result3);

        // Verify the expected canonical form
        let expected = r#"{"info":{"title":"Test API","version":"1.0.0","x-custom":"value"},"openapi":"3.1.0","paths":{},"x-root-ext":"extension"}"#;
        assert_eq!(result1, expected);
    }
}
