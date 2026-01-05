//! $ref resolution module - JSON Pointer fragment resolution

use serde_json::Value;
use thiserror::Error;

/// Parsed/normalized document node
pub type Node = serde_json::Value;

/// Error type for this module
pub type Error = Box<dyn std::error::Error>;

/// Errors that can occur during $ref resolution
#[derive(Debug, Error)]
pub enum RefError {
    #[error("Invalid $ref format: '{0}'")]
    InvalidRefFormat(String),

    #[error("Reference not found: '{0}'")]
    RefNotFound(String),

    #[error("Invalid JSON Pointer: '{0}'")]
    InvalidJsonPointer(String),

    #[error("Reference cycle detected: {0}")]
    CycleDetected(String),

    #[error("Remote references are not allowed: '{0}'")]
    RemoteRefNotAllowed(String),

    #[error("Maximum reference depth exceeded: {0}")]
    MaxDepthExceeded(usize),
}

/// Parsed $ref components: (optional_document_uri, json_pointer_fragment)
pub type ParsedRef = (Option<String>, Option<String>);

/// Parse a $ref value into its components
///
/// $ref values can be:
/// - Local JSON Pointer: "#/components/schemas/User"
/// - Remote URL: "https://example.com/schema.yaml#/components/schemas/User"
/// - Remote file: "./common.yaml#/components/schemas/Error"
///
/// This function returns the optional document URI and the JSON Pointer fragment.
pub fn parse_ref(ref_value: &str) -> Result<ParsedRef, RefError> {
    let ref_value = ref_value.trim();

    // Check for remote reference (contains :// or starts with ./ or ../)
    if is_remote_ref(ref_value) {
        // Split on # to separate document URI from fragment
        let parts: Vec<&str> = ref_value.splitn(2, '#').collect();

        let uri = parts.get(0).filter(|s| !s.is_empty()).map(|s| s.to_string());
        let fragment = parts.get(1).copied().unwrap_or("");
        let fragment_str = if fragment.is_empty() { None } else { Some(fragment.to_string()) };

        return Ok((uri, fragment_str));
    }

    // Local reference - must start with #
    if !ref_value.starts_with('#') {
        return Err(RefError::InvalidRefFormat(ref_value.to_string()));
    }

    // Extract the JSON Pointer fragment (everything after #)
    let fragment = &ref_value[1..]; // Skip the '#'

    if fragment.is_empty() {
        // Ref to root document
        Ok((None, Some("/".to_string())))
    } else if fragment.starts_with('/') {
        // Proper JSON Pointer
        Ok((None, Some(fragment.to_string())))
    } else {
        // Invalid - must start with / after #
        Err(RefError::InvalidRefFormat(ref_value.to_string()))
    }
}

/// Check if a $ref value is a remote reference
fn is_remote_ref(ref_value: &str) -> bool {
    // Check for URL with protocol (http://, https://)
    if ref_value.contains("://") {
        return true;
    }

    // Check for relative file reference (./ or ../)
    let trimmed = ref_value.trim();
    trimmed.starts_with("./") || trimmed.starts_with("../")
}

/// Resolve a JSON Pointer against a document root
///
/// JSON Pointer is a string syntax for identifying a specific value within a JSON document.
/// See RFC 6901: https://datatracker.ietf.org/doc/html/rfc6901
///
/// Examples:
/// - ""           -> document root
/// - "/users"     -> key "users" at root
/// - "/users/0"   -> first element of "users" array
/// - "/components/schemas/User" -> nested path
pub fn resolve_json_pointer<'a>(doc: &'a Value, pointer: &str) -> Result<&'a Value, RefError> {
    if pointer == "/" || pointer == "" {
        return Ok(doc);
    }

    // Must start with /
    if !pointer.starts_with('/') {
        return Err(RefError::InvalidJsonPointer(pointer.to_string()));
    }

    // Split by / and traverse
    let tokens: Vec<&str> = pointer[1..].split('/').collect();
    let mut current = doc;

    for token in tokens {
        // Unescape JSON Pointer escapes (~1 for /, ~0 for ~)
        let unescaped = unescape_json_pointer(token);

        current = match current {
            Value::Object(map) => map.get(&unescaped)
                .ok_or_else(|| RefError::RefNotFound(format!("{}/{}", pointer, unescaped)))?,
            Value::Array(arr) => {
                // Array indices must be numeric
                let idx: usize = unescaped.parse()
                    .map_err(|_| RefError::InvalidJsonPointer(format!("{} - '{}' is not a valid array index", pointer, unescaped)))?;

                arr.get(idx)
                    .ok_or_else(|| RefError::RefNotFound(format!("{}[{}] - array index out of bounds", pointer, idx)))?
            }
            _ => return Err(RefError::RefNotFound(format!("{} - cannot index into primitive value", pointer))),
        };
    }

    Ok(current)
}

/// Unescape a JSON Pointer token
///
/// JSON Pointer uses ~1 for / and ~0 for ~
fn unescape_json_pointer(token: &str) -> String {
    token.replace("~1", "/").replace("~0", "~")
}

/// Escape a string for use in a JSON Pointer
pub fn escape_json_pointer(s: &str) -> String {
    s.replace('~', "~0").replace('/', "~1")
}

/// Resolve a local $ref within a document
///
/// This function parses the $ref value and resolves it against the document root.
/// Only local references (starting with #) are supported by this function.
///
/// # Arguments
/// * `doc` - The root document to resolve against
/// * `ref_value` - The $ref string value (e.g., "#/components/schemas/User")
///
/// # Returns
/// A reference to the resolved value, or an error if the reference is invalid
pub fn resolve_local_ref<'a>(doc: &'a Value, ref_value: &str) -> Result<&'a Value, RefError> {
    resolve_local_ref_with_cycle_detection(doc, ref_value, &mut Vec::new())
}

/// Resolve a local $ref with cycle detection
///
/// This is the internal implementation that tracks the resolution path
/// to detect cycles. The `path` parameter contains the JSON Pointer strings
/// of all $refs in the current resolution chain.
///
/// # Arguments
/// * `doc` - The root document to resolve against
/// * `ref_value` - The $ref string value to resolve
/// * `path` - The current resolution path (visited $refs in order)
fn resolve_local_ref_with_cycle_detection<'a>(
    doc: &'a Value,
    ref_value: &str,
    path: &mut Vec<String>,
) -> Result<&'a Value, RefError> {
    // Parse the $ref value
    let (_uri, fragment) = parse_ref(ref_value)?;

    // Check for remote reference (not supported)
    if _uri.is_some() {
        return Err(RefError::RemoteRefNotAllowed(ref_value.to_string()));
    }

    // Get the JSON Pointer fragment
    let fragment = fragment.ok_or_else(|| {
        RefError::InvalidRefFormat(ref_value.to_string())
    })?;

    // Check for cycle: if this fragment is already in our path, we have a cycle
    if let Some(idx) = path.iter().position(|p| p == &fragment) {
        // Build a readable cycle path
        let cycle_path: Vec<&str> = path[idx..].iter().map(|s| s.as_str()).collect();
        let cycle_path_str = cycle_path.iter().map(|s| format!("#{}", s)).collect::<Vec<_>>().join(" -> ");
        return Err(RefError::CycleDetected(format!("{} -> {}", cycle_path_str, ref_value)));
    }

    // Add current fragment to path
    path.push(fragment.clone());

    // Resolve the JSON Pointer
    let resolved = resolve_json_pointer(doc, &fragment)?;

    // Check if the resolved value itself contains a $ref
    if let Some(nested_ref) = resolved.get("$ref") {
        if let Some(nested_ref_str) = nested_ref.as_str() {
            // Recursively resolve the nested $ref
            // Note: this uses the same doc (local refs only)
            let result = resolve_local_ref_with_cycle_detection(doc, nested_ref_str, path)?;
            // Pop the current path after successful nested resolution
            path.pop();
            return Ok(result);
        }
    }

    // Pop the current path before returning
    path.pop();

    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_parse_ref_local() {
        let (uri, fragment) = parse_ref("#/components/schemas/User").unwrap();
        assert!(uri.is_none());
        assert_eq!(fragment, Some("/components/schemas/User".to_string()));
    }

    #[test]
    fn test_parse_ref_root() {
        let (uri, fragment) = parse_ref("#").unwrap();
        assert!(uri.is_none());
        assert_eq!(fragment, Some("/".to_string()));
    }

    #[test]
    fn test_parse_ref_no_hash() {
        let result = parse_ref("/components/schemas/User");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_ref_invalid_no_slash() {
        let result = parse_ref("#components/schemas/User");
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_ref_remote() {
        let (uri, fragment) = parse_ref("https://example.com/schema.yaml#/components/schemas/User").unwrap();
        assert_eq!(uri, Some("https://example.com/schema.yaml".to_string()));
        assert_eq!(fragment, Some("/components/schemas/User".to_string()));
    }

    #[test]
    fn test_parse_ref_relative_file() {
        let (uri, fragment) = parse_ref("./common.yaml#/definitions/Error").unwrap();
        assert_eq!(uri, Some("./common.yaml".to_string()));
        assert_eq!(fragment, Some("/definitions/Error".to_string()));
    }

    #[test]
    fn test_is_remote_ref() {
        assert!(is_remote_ref("https://example.com/schema.yaml"));
        assert!(is_remote_ref("http://localhost:8080/api.json#/defs"));
        assert!(is_remote_ref("./common.yaml"));
        assert!(is_remote_ref("../shared/types.json"));
        assert!(!is_remote_ref("#/components/schemas/User"));
        assert!(!is_remote_ref("#"));
    }

    #[test]
    fn test_resolve_json_pointer_root() {
        let doc = json!({"key": "value"});
        let result = resolve_json_pointer(&doc, "/").unwrap();
        assert_eq!(result, &doc);
    }

    #[test]
    fn test_resolve_json_pointer_nested() {
        let doc = json!({
            "components": {
                "schemas": {
                    "User": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"}
                        }
                    }
                }
            }
        });

        let result = resolve_json_pointer(&doc, "/components/schemas/User").unwrap();
        assert_eq!(result["type"], "object");
        assert!(result["properties"].is_object());
    }

    #[test]
    fn test_resolve_json_pointer_array() {
        let doc = json!({
            "items": [
                {"name": "first"},
                {"name": "second"}
            ]
        });

        let result = resolve_json_pointer(&doc, "/items/0").unwrap();
        assert_eq!(result["name"], "first");

        let result = resolve_json_pointer(&doc, "/items/1").unwrap();
        assert_eq!(result["name"], "second");
    }

    #[test]
    fn test_resolve_json_pointer_not_found() {
        let doc = json!({"key": "value"});
        let result = resolve_json_pointer(&doc, "/nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_resolve_json_pointer_invalid_index() {
        let doc = json!({"items": []});
        let result = resolve_json_pointer(&doc, "/items/0");
        assert!(result.is_err());

        let result = resolve_json_pointer(&doc, "/items/abc");
        assert!(result.is_err());
    }

    #[test]
    fn test_resolve_json_pointer_with_tilde_escape() {
        let doc = json!({
            "a~b": "value1",
            "a/b": "value2"
        });

        // ~0 encodes to ~, ~1 encodes to /
        let result = resolve_json_pointer(&doc, "/a~0b").unwrap();
        assert_eq!(result, "value1");

        let result = resolve_json_pointer(&doc, "/a~1b").unwrap();
        assert_eq!(result, "value2");
    }

    #[test]
    fn test_unescape_json_pointer() {
        assert_eq!(unescape_json_pointer("a~0b"), "a~b");
        assert_eq!(unescape_json_pointer("a~1b"), "a/b");
        assert_eq!(unescape_json_pointer("a~1~0b"), "a/~b");
        assert_eq!(unescape_json_pointer("normal"), "normal");
    }

    #[test]
    fn test_escape_json_pointer() {
        assert_eq!(escape_json_pointer("a~b"), "a~0b");
        assert_eq!(escape_json_pointer("a/b"), "a~1b");
        assert_eq!(escape_json_pointer("a/~b"), "a~1~0b");
        assert_eq!(escape_json_pointer("normal"), "normal");
    }

    #[test]
    fn test_resolve_local_ref_simple() {
        let doc = json!({
            "components": {
                "schemas": {
                    "User": {"type": "object"}
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/components/schemas/User").unwrap();
        assert_eq!(result["type"], "object");
    }

    #[test]
    fn test_resolve_local_ref_root() {
        let doc = json!({"openapi": "3.1.0"});
        let result = resolve_local_ref(&doc, "#").unwrap();
        assert_eq!(result["openapi"], "3.1.0");
    }

    #[test]
    fn test_resolve_local_ref_remote_rejected() {
        let doc = json!({});
        let result = resolve_local_ref(&doc, "https://example.com/schema.yaml");
        assert!(matches!(result, Err(RefError::RemoteRefNotAllowed(_))));
    }

    #[test]
    fn test_resolve_local_ref_nested() {
        let doc = json!({
            "$defs": {
                "base": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "string"}
                    }
                },
                "extended": {
                    "allOf": [{"$ref": "#/$defs/base"}],
                    "properties": {
                        "name": {"type": "string"}
                    }
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/$defs/base").unwrap();
        assert_eq!(result["type"], "object");
        assert!(result["properties"]["id"].is_object());
    }

    // Tests for cycle detection

    #[test]
    fn test_resolve_local_ref_direct_cycle() {
        // A -> A (direct self-reference)
        let doc = json!({
            "components": {
                "schemas": {
                    "Circular": {
                        "$ref": "#/components/schemas/Circular"
                    }
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/components/schemas/Circular");
        assert!(matches!(result, Err(RefError::CycleDetected(_))));
    }

    #[test]
    fn test_resolve_local_ref_two_node_cycle() {
        // A -> B -> A
        let doc = json!({
            "components": {
                "schemas": {
                    "A": {"$ref": "#/components/schemas/B"},
                    "B": {"$ref": "#/components/schemas/A"}
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/components/schemas/A");
        assert!(matches!(result, Err(RefError::CycleDetected(_))));

        // Check the error message contains the cycle path
        if let Err(RefError::CycleDetected(msg)) = result {
            assert!(msg.contains("A"));
            assert!(msg.contains("B"));
        }
    }

    #[test]
    fn test_resolve_local_ref_three_node_cycle() {
        // A -> B -> C -> B
        let doc = json!({
            "components": {
                "schemas": {
                    "A": {"$ref": "#/components/schemas/B"},
                    "B": {"$ref": "#/components/schemas/C"},
                    "C": {"$ref": "#/components/schemas/B"}
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/components/schemas/A");
        assert!(matches!(result, Err(RefError::CycleDetected(_))));
    }

    #[test]
    fn test_resolve_local_ref_chain_no_cycle() {
        // A -> B -> C -> D (linear chain, no cycle)
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/D"},
                "D": {"type": "string"}
            }
        });

        let result = resolve_local_ref(&doc, "#/$defs/A").unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_chain_with_final_value() {
        // A -> B -> C -> (actual schema)
        let doc = json!({
            "components": {
                "schemas": {
                    "UserRef": {"$ref": "#/components/schemas/UserBase"},
                    "UserBase": {"$ref": "#/components/schemas/User"},
                    "User": {
                        "type": "object",
                        "properties": {
                            "id": {"type": "string"}
                        }
                    }
                }
            }
        });

        let result = resolve_local_ref(&doc, "#/components/schemas/UserRef").unwrap();
        assert_eq!(result["type"], "object");
        assert!(result["properties"]["id"].is_object());
    }

    #[test]
    fn test_resolve_local_ref_self_referencing_cycle() {
        // Self-referencing schemas through $ref create cycles
        let doc = json!({
            "components": {
                "schemas": {
                    "Node": {
                        "type": "object",
                        "properties": {
                            "value": {"type": "string"},
                            "next": {"$ref": "#/components/schemas/Node"}
                        }
                    }
                }
            }
        });

        // This creates a cycle when resolving: Node -> Node (through properties.next)
        // Note: Our current implementation only detects $ref cycles at the top level,
        // not nested within properties. This test documents current behavior.
        let result = resolve_local_ref(&doc, "#/components/schemas/Node");
        // Currently returns the schema object (doesn't traverse into properties)
        assert!(result.is_ok());
        assert_eq!(result.unwrap()["type"], "object");
    }

    #[test]
    fn test_resolve_local_ref_no_false_positive() {
        // Ensure we don't detect cycles when there are none
        let doc = json!({
            "components": {
                "schemas": {
                    "Common": {"type": "string"},
                    "User": {"$ref": "#/components/schemas/Common"},
                    "Post": {"$ref": "#/components/schemas/Common"}
                }
            }
        });

        // Both User and Post should resolve to Common without cycles
        let result1 = resolve_local_ref(&doc, "#/components/schemas/User").unwrap();
        assert_eq!(result1["type"], "string");

        let result2 = resolve_local_ref(&doc, "#/components/schemas/Post").unwrap();
        assert_eq!(result2["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_multiple_chains_no_cycle() {
        // Multiple schemas pointing to the same base
        let doc = json!({
            "$defs": {
                "Base": {
                    "type": "object",
                    "properties": {"id": {"type": "string"}}
                },
                "A": {"$ref": "#/$defs/Base"},
                "B": {"$ref": "#/$defs/Base"},
                "C": {"$ref": "#/$defs/Base"}
            }
        });

        // All should resolve successfully
        let result_a = resolve_local_ref(&doc, "#/$defs/A").unwrap();
        assert_eq!(result_a["type"], "object");

        let result_b = resolve_local_ref(&doc, "#/$defs/B").unwrap();
        assert_eq!(result_b["type"], "object");

        let result_c = resolve_local_ref(&doc, "#/$defs/C").unwrap();
        assert_eq!(result_c["type"], "object");
    }
}

