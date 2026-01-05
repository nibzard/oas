//! $ref resolution module - JSON Pointer fragment resolution

use serde_json::Value;
use thiserror::Error;

/// Remote ref allowlist pattern
#[derive(Debug, Clone)]
pub enum RemoteRefAllowlist {
    /// No remote refs allowed
    None,
    /// Allow all remote refs
    All,
    /// Allow refs matching a glob pattern (e.g., "https://example.com/**")
    Pattern(String),
}

impl RemoteRefAllowlist {
    /// Check if a remote URI is allowed by this allowlist
    pub fn allows(&self, uri: &str) -> bool {
        match self {
            RemoteRefAllowlist::None => false,
            RemoteRefAllowlist::All => true,
            RemoteRefAllowlist::Pattern(pattern) => {
                // Simple glob matching: ** matches any sequence, * matches any segment
                // For now, implement basic prefix matching for common patterns
                if pattern.ends_with("/**") {
                    let prefix = &pattern[..pattern.len() - 3];
                    uri.starts_with(prefix)
                } else if pattern.contains('*') {
                    // For patterns with * in the middle, do basic matching
                    // Split by * and check parts
                    let parts: Vec<&str> = pattern.split('*').collect();
                    if parts.len() == 2 {
                        uri.starts_with(parts[0]) && uri.ends_with(parts[1])
                    } else {
                        // Fallback to exact match for complex patterns
                        uri == pattern
                    }
                } else {
                    // Exact match
                    uri == pattern
                }
            }
        }
    }
}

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

    #[error("Remote reference not in allowlist: '{0}'")]
    RemoteRefNotInAllowlist(String),

    #[error("Maximum reference depth exceeded: {0}")]
    MaxDepthExceeded(usize),

    #[error("Maximum reference count exceeded: {0}")]
    MaxCountExceeded(usize),
}

impl RefError {
    /// Returns a deterministic sort key for ordering errors consistently
    ///
    /// The ordering is:
    /// 1. Error type (by declaration order in enum)
    /// 2. For errors with string values: alphabetical by message
    /// 3. For errors with numeric values: ascending by value
    pub fn sort_key(&self) -> (usize, SortValue) {
        let type_id = match self {
            RefError::InvalidRefFormat(_) => 0,
            RefError::RefNotFound(_) => 1,
            RefError::InvalidJsonPointer(_) => 2,
            RefError::CycleDetected(_) => 3,
            RefError::RemoteRefNotAllowed(_) => 4,
            RefError::RemoteRefNotInAllowlist(_) => 5,
            RefError::MaxDepthExceeded(_) => 6,
            RefError::MaxCountExceeded(_) => 7,
        };
        let value_key = match self {
            RefError::InvalidRefFormat(s) => SortValue::String(s.clone()),
            RefError::RefNotFound(s) => SortValue::String(s.clone()),
            RefError::InvalidJsonPointer(s) => SortValue::String(s.clone()),
            RefError::CycleDetected(s) => SortValue::String(s.clone()),
            RefError::RemoteRefNotAllowed(s) => SortValue::String(s.clone()),
            RefError::RemoteRefNotInAllowlist(s) => SortValue::String(s.clone()),
            RefError::MaxDepthExceeded(n) => SortValue::Number(*n),
            RefError::MaxCountExceeded(n) => SortValue::Number(*n),
        };
        (type_id, value_key)
    }
}

/// Sort value for errors - either string or numeric
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum SortValue {
    String(String),
    Number(usize),
}

// Implement PartialEq and Eq for deterministic ordering
impl PartialEq for RefError {
    fn eq(&self, other: &Self) -> bool {
        self.sort_key() == other.sort_key()
    }
}

impl Eq for RefError {}

// Implement Ord and PartialOrd for sorting
impl PartialOrd for RefError {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RefError {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.sort_key().cmp(&other.sort_key())
    }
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
    resolve_local_ref_with_bounds(doc, ref_value, &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::None)
}

/// Resolve a local $ref with bounds checking
///
/// This function resolves a $ref with cycle detection, depth limits, count limits, and allowlist checking.
///
/// # Arguments
/// * `doc` - The root document to resolve against
/// * `ref_value` - The $ref string value to resolve
/// * `path` - The current resolution path (for cycle detection)
/// * `max_depth` - Maximum resolution depth (to prevent deep chains)
/// * `max_count` - Maximum total number of $ref resolutions (to prevent excessive traversal)
/// * `allowlist` - Remote ref allowlist (for allowing specific remote refs)
pub fn resolve_local_ref_with_bounds<'a>(
    doc: &'a Value,
    ref_value: &str,
    path: &mut Vec<String>,
    max_depth: usize,
    max_count: usize,
    allowlist: &RemoteRefAllowlist,
) -> Result<&'a Value, RefError> {
    resolve_local_ref_with_depth_and_count(doc, ref_value, path, 0, max_depth, 0, max_count, allowlist)
}

/// Internal resolution function with depth and count tracking
///
/// # Arguments
/// * `doc` - The root document to resolve against
/// * `ref_value` - The $ref string value to resolve
/// * `path` - The current resolution path (for cycle detection)
/// * `current_depth` - Current depth in the resolution chain
/// * `max_depth` - Maximum allowed depth (0 means no nested refs allowed)
/// * `current_count` - Current number of $ref resolutions performed
/// * `max_count` - Maximum total number of $ref resolutions allowed
/// * `allowlist` - Remote ref allowlist
fn resolve_local_ref_with_depth_and_count<'a>(
    doc: &'a Value,
    ref_value: &str,
    path: &mut Vec<String>,
    current_depth: usize,
    max_depth: usize,
    current_count: usize,
    max_count: usize,
    allowlist: &RemoteRefAllowlist,
) -> Result<&'a Value, RefError> {
    // Parse the $ref value
    let (uri, fragment) = parse_ref(ref_value)?;

    // Check for remote reference against allowlist
    if let Some(uri_str) = uri {
        if allowlist.allows(&uri_str) {
            // Remote ref is allowed - for now return a stub error
            // TODO: Implement actual remote ref fetching
            return Err(RefError::RemoteRefNotAllowed(format!("Remote ref allowed but not yet implemented: {}", uri_str)));
        } else {
            return Err(RefError::RemoteRefNotInAllowlist(ref_value.to_string()));
        }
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
            // Increment count for the next resolution (only when following nested refs)
            let next_count = current_count + 1;

            // Check count limit before following nested ref
            if next_count > max_count {
                path.pop();
                return Err(RefError::MaxCountExceeded(max_count));
            }

            // Check depth limit before following nested ref
            let next_depth = current_depth + 1;
            if next_depth > max_depth {
                path.pop();
                return Err(RefError::MaxDepthExceeded(max_depth));
            }

            // Recursively resolve the nested $ref with increased depth and count
            // Note: this uses the same doc (local refs only)
            let result = resolve_local_ref_with_depth_and_count(
                doc,
                nested_ref_str,
                path,
                next_depth,
                max_depth,
                next_count,
                max_count,
                allowlist,
            )?;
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
        // Remote refs are not in allowlist by default
        assert!(matches!(result, Err(RefError::RemoteRefNotInAllowlist(_))));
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

    // Tests for depth bounds

    #[test]
    fn test_resolve_local_ref_depth_limit_zero() {
        // max_depth=0 allows initial lookup but no nested $refs
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 0, usize::MAX, &RemoteRefAllowlist::None);
        // Depth 0 means we can lookup A, but can't follow nested $ref to B
        assert!(matches!(result, Err(RefError::MaxDepthExceeded(0))));
    }

    #[test]
    fn test_resolve_local_ref_depth_limit_one() {
        // max_depth=1 should allow one level of $ref resolution
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 1, usize::MAX, &RemoteRefAllowlist::None);
        // Depth 1 allows A -> B (depth 1), but not B -> C (would be depth 2)
        assert!(matches!(result, Err(RefError::MaxDepthExceeded(1))));
    }

    #[test]
    fn test_resolve_local_ref_depth_limit_sufficient() {
        // max_depth=3 should allow A -> B -> C -> D (3 nested refs)
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/D"},
                "D": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 3, usize::MAX, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_depth_default_unlimited() {
        // Default resolve_local_ref should have effectively unlimited depth
        let doc = json!({
            "$defs": {
                "L1": {"$ref": "#/$defs/L2"},
                "L2": {"$ref": "#/$defs/L3"},
                "L3": {"$ref": "#/$defs/L4"},
                "L4": {"$ref": "#/$defs/L5"},
                "L5": {"type": "string"}
            }
        });

        let result = resolve_local_ref(&doc, "#/$defs/L1").unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_depth_limit_with_cycle() {
        // Depth limit should take precedence over cycle detection
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/A"}
            }
        });

        // With depth limit 2, we should hit depth limit before cycle
        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 2, usize::MAX, &RemoteRefAllowlist::None);
        assert!(matches!(result, Err(RefError::MaxDepthExceeded(2))));
    }

    #[test]
    fn test_resolve_local_ref_no_ref_no_depth_cost() {
        // Resolving a value without $ref should not count against depth
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 0, usize::MAX, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_max_depth_exceeded_error_message() {
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 0, usize::MAX, &RemoteRefAllowlist::None);
        if let Err(RefError::MaxDepthExceeded(depth)) = result {
            assert_eq!(depth, 0);
        } else {
            panic!("Expected MaxDepthExceeded error");
        }
    }

    // Tests for count bounds

    #[test]
    fn test_resolve_local_ref_count_limit_zero() {
        // max_count=0 means no $ref resolutions allowed
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 0, &RemoteRefAllowlist::None);
        // Count 0 means we can't resolve any $refs at all
        assert!(matches!(result, Err(RefError::MaxCountExceeded(0))));
    }

    #[test]
    fn test_resolve_local_ref_count_limit_one() {
        // max_count=1 should allow one $ref resolution
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 1, &RemoteRefAllowlist::None);
        // Count 1 allows A -> B (1 resolution), but not B -> C (would be 2)
        assert!(matches!(result, Err(RefError::MaxCountExceeded(1))));
    }

    #[test]
    fn test_resolve_local_ref_count_limit_sufficient() {
        // max_count=3 should allow A -> B -> C -> D (3 resolutions)
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/D"},
                "D": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 3, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_count_default_unlimited() {
        // Default resolve_local_ref should have effectively unlimited count
        let doc = json!({
            "$defs": {
                "L1": {"$ref": "#/$defs/L2"},
                "L2": {"$ref": "#/$defs/L3"},
                "L3": {"$ref": "#/$defs/L4"},
                "L4": {"$ref": "#/$defs/L5"},
                "L5": {"type": "string"}
            }
        });

        let result = resolve_local_ref(&doc, "#/$defs/L1").unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_count_limit_with_cycle() {
        // Count limit should trigger before cycle detection
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"$ref": "#/$defs/A"}
            }
        });

        // With count limit 2, we should hit count limit before cycle
        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 2, &RemoteRefAllowlist::None);
        assert!(matches!(result, Err(RefError::MaxCountExceeded(2))));
    }

    #[test]
    fn test_resolve_local_ref_no_ref_no_count_cost() {
        // Resolving a value without $ref should not count against count
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 0, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result["type"], "string");
    }

    #[test]
    fn test_resolve_local_ref_max_count_exceeded_error_message() {
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 0, &RemoteRefAllowlist::None);
        if let Err(RefError::MaxCountExceeded(count)) = result {
            assert_eq!(count, 0);
        } else {
            panic!("Expected MaxCountExceeded error");
        }
    }

    #[test]
    fn test_resolve_local_ref_depth_and_count_limits_together() {
        // Test that both limits work together
        let doc = json!({
            "$defs": {
                "A": {"$ref": "#/$defs/B"},
                "B": {"$ref": "#/$defs/C"},
                "C": {"type": "string"}
            }
        });

        // Depth limit should trigger first
        let result1 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 1, usize::MAX, &RemoteRefAllowlist::None);
        assert!(matches!(result1, Err(RefError::MaxDepthExceeded(1))));

        // Count limit should trigger first
        let result2 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, 1, &RemoteRefAllowlist::None);
        assert!(matches!(result2, Err(RefError::MaxCountExceeded(1))));

        // Both limits should be sufficient
        let result3 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), 5, 5, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result3["type"], "string");
    }

    // Tests for remote ref allowlist

    #[test]
    fn test_allowlist_none_blocks_all_remotes() {
        // Default allowlist (None) should block all remote refs
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "https://example.com/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::None);
        assert!(matches!(result, Err(RefError::RemoteRefNotInAllowlist(_))));
    }

    #[test]
    fn test_allowlist_all_allows_any_remote() {
        // All allowlist should allow any remote ref (but return not implemented error)
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "https://example.com/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::All);
        assert!(matches!(result, Err(RefError::RemoteRefNotAllowed(_))));
    }

    #[test]
    fn test_allowlist_pattern_prefix_match() {
        // Pattern allowlist with ** should match prefix
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        // Should allow
        let result1 = resolve_local_ref_with_bounds(&doc, "https://example.com/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/**".to_string()));
        assert!(matches!(result1, Err(RefError::RemoteRefNotAllowed(_))));

        // Should not allow different domain
        let result2 = resolve_local_ref_with_bounds(&doc, "https://other.com/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/**".to_string()));
        assert!(matches!(result2, Err(RefError::RemoteRefNotInAllowlist(_))));
    }

    #[test]
    fn test_allowlist_pattern_exact_match() {
        // Pattern allowlist without wildcards should require exact match
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        // Exact match should be allowed
        let result1 = resolve_local_ref_with_bounds(&doc, "https://example.com/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/schema.json".to_string()));
        assert!(matches!(result1, Err(RefError::RemoteRefNotAllowed(_))));

        // Different path should not be allowed
        let result2 = resolve_local_ref_with_bounds(&doc, "https://example.com/other.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/schema.json".to_string()));
        assert!(matches!(result2, Err(RefError::RemoteRefNotInAllowlist(_))));
    }

    #[test]
    fn test_allowlist_pattern_wildcard_middle() {
        // Pattern with * in the middle should match prefix and suffix
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        let result = resolve_local_ref_with_bounds(&doc, "https://example.com/v1/schema.json", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/*.json".to_string()));
        assert!(matches!(result, Err(RefError::RemoteRefNotAllowed(_))));
    }

    #[test]
    fn test_local_refs_work_with_any_allowlist() {
        // Local refs should work regardless of allowlist setting
        let doc = json!({
            "$defs": {
                "A": {"type": "string"}
            }
        });

        // Local refs should work with None allowlist
        let result1 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::None).unwrap();
        assert_eq!(result1["type"], "string");

        // Local refs should work with All allowlist
        let result2 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::All).unwrap();
        assert_eq!(result2["type"], "string");

        // Local refs should work with Pattern allowlist
        let result3 = resolve_local_ref_with_bounds(&doc, "#/$defs/A", &mut Vec::new(), usize::MAX, usize::MAX, &RemoteRefAllowlist::Pattern("https://example.com/**".to_string())).unwrap();
        assert_eq!(result3["type"], "string");
    }

    // Tests for deterministic error ordering

    #[test]
    fn test_ref_error_ordering_by_type() {
        // Errors should be ordered by type first
        let err1 = RefError::InvalidRefFormat("test".to_string());
        let err2 = RefError::RefNotFound("test".to_string());
        let err3 = RefError::MaxDepthExceeded(5);

        let mut errors = vec![&err3, &err1, &err2];
        errors.sort();
        assert_eq!(errors[0].sort_key().0, err1.sort_key().0);
        assert_eq!(errors[1].sort_key().0, err2.sort_key().0);
        assert_eq!(errors[2].sort_key().0, err3.sort_key().0);
    }

    #[test]
    fn test_ref_error_ordering_by_value_string() {
        // String errors of same type should be ordered alphabetically
        let err1 = RefError::RemoteRefNotAllowed("https://a.com".to_string());
        let err2 = RefError::RemoteRefNotAllowed("https://b.com".to_string());
        let err3 = RefError::RemoteRefNotAllowed("https://c.com".to_string());

        let mut errors = vec![&err3, &err1, &err2];
        errors.sort();
        assert_eq!(errors[0], &err1);
        assert_eq!(errors[1], &err2);
        assert_eq!(errors[2], &err3);
    }

    #[test]
    fn test_ref_error_ordering_by_value_numeric() {
        // Numeric errors should be ordered ascending
        let err1 = RefError::MaxDepthExceeded(1);
        let err2 = RefError::MaxDepthExceeded(5);
        let err3 = RefError::MaxDepthExceeded(10);

        let mut errors = vec![&err3, &err1, &err2];
        errors.sort();
        assert_eq!(errors[0], &err1);
        assert_eq!(errors[1], &err2);
        assert_eq!(errors[2], &err3);
    }

    #[test]
    fn test_ref_error_equality() {
        // Errors with same type and value should be equal
        let err1 = RefError::MaxDepthExceeded(5);
        let err2 = RefError::MaxDepthExceeded(5);
        assert_eq!(err1, err2);

        let err3 = RefError::RemoteRefNotAllowed("https://example.com".to_string());
        let err4 = RefError::RemoteRefNotAllowed("https://example.com".to_string());
        assert_eq!(err3, err4);
    }

    #[test]
    fn test_ref_error_partial_ord() {
        // PartialOrd should behave consistently with Ord
        let err1 = RefError::InvalidRefFormat("a".to_string());
        let err2 = RefError::InvalidRefFormat("b".to_string());

        assert_eq!(err1.partial_cmp(&err2), Some(std::cmp::Ordering::Less));
        assert_eq!(err2.partial_cmp(&err1), Some(std::cmp::Ordering::Greater));
        assert_eq!(err1.partial_cmp(&err1), Some(std::cmp::Ordering::Equal));
    }
}

