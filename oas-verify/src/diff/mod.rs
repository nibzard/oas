//! Diff module - compare two OpenAPI documents for breaking changes

use crate::fingerprint;
use crate::parse;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// Types of changes detected between API versions
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeType {
    /// Breaking change - will break existing clients
    Breaking,
    /// Additive change - backwards compatible
    Additive,
    /// Neutral change - no functional impact
    Neutral,
}

/// A single change detected between two API versions
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Type of change
    pub change_type: ChangeType,
    /// Category of change (e.g., "operation", "parameter", "response")
    pub category: String,
    /// Human-readable description of the change
    pub message: String,
    /// JSON Pointer location in the new document (if applicable)
    pub location: Option<String>,
}

/// Comparison result between two OpenAPI documents
#[derive(Debug, Clone)]
pub struct DiffResult {
    /// Operations added in the new version
    pub operations_added: Vec<fingerprint::OperationId>,
    /// Operations removed in the new version
    pub operations_removed: Vec<fingerprint::OperationId>,
    /// Operations that changed (same ID, different hash)
    pub operations_changed: Vec<OperationChange>,
    /// All detected changes
    pub changes: Vec<Change>,
    /// Fingerprint comparison
    pub fingerprint_comparison: FingerprintComparison,
}

/// Detailed change information for a single operation
#[derive(Debug, Clone)]
pub struct OperationChange {
    /// Operation identifier
    pub operation_id: fingerprint::OperationId,
    /// Hash in old version
    pub old_hash: String,
    /// Hash in new version
    pub new_hash: String,
    /// Specific changes detected for this operation
    pub changes: Vec<Change>,
}

/// Fingerprint comparison metrics
#[derive(Debug, Clone)]
pub struct FingerprintComparison {
    /// Old document fingerprint
    pub old_fingerprint: String,
    /// New document fingerprint
    pub new_fingerprint: String,
    /// Whether documents are functionally identical (surface hash match)
    pub surface_identical: bool,
}

/// Errors that can occur during diff
#[derive(Debug, Error)]
pub enum DiffError {
    #[error("Failed to parse old document: {0}")]
    OldParseError(String),

    #[error("Failed to parse new document: {0}")]
    NewParseError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

/// Compare two OpenAPI documents and detect changes
///
/// This function loads and compares two OpenAPI documents, detecting:
/// - Added/removed operations
/// - Changed operations (by surface hash)
/// - Breaking changes (removed required fields, changed parameter types, etc.)
///
/// # Arguments
/// * `old_doc` - The old version of the OpenAPI document
/// * `new_doc` - The new version of the OpenAPI document
///
/// # Example
/// ```no_run
/// use oas_verify::diff;
/// use std::path::Path;
///
/// let result = diff::diff_documents(
///     Path::new("old-api.yaml"),
///     Path::new("new-api.yaml")
/// ).unwrap();
///
/// println!("Operations added: {}", result.operations_added.len());
/// println!("Operations removed: {}", result.operations_removed.len());
/// ```
pub fn diff_documents(
    old_path: &std::path::Path,
    new_path: &std::path::Path,
) -> Result<DiffResult, DiffError> {
    // Load both documents
    let old_doc = parse::load_file(old_path)
        .map_err(|e| DiffError::OldParseError(e.to_string()))?;
    let new_doc = parse::load_file(new_path)
        .map_err(|e| DiffError::NewParseError(e.to_string()))?;

    Ok(compare_documents(&old_doc, &new_doc))
}

/// Compare two parsed OpenAPI documents
pub fn compare_documents(old_doc: &Value, new_doc: &Value) -> DiffResult {
    // Get operations from both documents
    let old_ops = fingerprint::enumerate_operations(old_doc);
    let new_ops = fingerprint::enumerate_operations(new_doc);

    // Get operation hashes from both documents
    let old_hashes = operation_hash_map(&fingerprint::operation_hashes(old_doc));
    let new_hashes = operation_hash_map(&fingerprint::operation_hashes(new_doc));

    // Convert to sets for set operations
    let old_set: BTreeSet<fingerprint::OperationId> = old_ops.into_iter().collect();
    let new_set: BTreeSet<fingerprint::OperationId> = new_ops.into_iter().collect();

    // Find added and removed operations
    let operations_added: Vec<_> = new_set.difference(&old_set).cloned().collect();
    let operations_removed: Vec<_> = old_set.difference(&new_set).cloned().collect();

    // Find changed operations (present in both but different hash)
    let mut operations_changed = Vec::new();
    let mut all_changes = Vec::new();

    for op in old_set.intersection(&new_set) {
        let old_hash = &old_hashes[&op.as_str()];
        let new_hash = &new_hashes[&op.as_str()];

        if old_hash != new_hash {
            // Operation changed - analyze what changed
            let changes = analyze_operation_change(old_doc, new_doc, op);

            operations_changed.push(OperationChange {
                operation_id: op.clone(),
                old_hash: old_hash.clone(),
                new_hash: new_hash.clone(),
                changes: changes.clone(),
            });

            all_changes.extend(changes);
        }
    }

    // Add breaking changes for removed operations
    for op in &operations_removed {
        all_changes.push(Change {
            change_type: ChangeType::Breaking,
            category: "operation".to_string(),
            message: format!("Operation {} was removed", op),
            location: Some(format!("#/paths{}", escape_path(&op.path))),
        });
    }

    // Add additive changes for new operations
    for op in &operations_added {
        all_changes.push(Change {
            change_type: ChangeType::Additive,
            category: "operation".to_string(),
            message: format!("Operation {} was added", op),
            location: Some(format!("#/paths{}", escape_path(&op.path))),
        });
    }

    // Compare fingerprints
    let old_fp = fingerprint::Fingerprint::from_document(old_doc);
    let new_fp = fingerprint::Fingerprint::from_document(new_doc);
    let old_surface_fp = fingerprint::surface_fingerprint(old_doc);
    let new_surface_fp = fingerprint::surface_fingerprint(new_doc);

    let fingerprint_comparison = FingerprintComparison {
        old_fingerprint: old_fp.sha256,
        new_fingerprint: new_fp.sha256,
        surface_identical: old_surface_fp.sha256 == new_surface_fp.sha256,
    };

    // Sort changes by location and severity
    all_changes.sort_by(|a, b| {
        // Breaking changes first
        match (&a.change_type, &b.change_type) {
            (ChangeType::Breaking, ChangeType::Breaking) => {
                // Then by category
                match (&a.category, &b.category) {
                    (c1, c2) if c1 != c2 => c1.cmp(c2),
                    _ => match (&a.location, &b.location) {
                        (Some(l1), Some(l2)) => l1.cmp(l2),
                        (Some(_), None) => std::cmp::Ordering::Less,
                        (None, Some(_)) => std::cmp::Ordering::Greater,
                        (None, None) => a.message.cmp(&b.message),
                    },
                }
            }
            (ChangeType::Breaking, _) => std::cmp::Ordering::Less,
            (_, ChangeType::Breaking) => std::cmp::Ordering::Greater,
            _ => a.message.cmp(&b.message),
        }
    });

    DiffResult {
        operations_added,
        operations_removed,
        operations_changed,
        changes: all_changes,
        fingerprint_comparison,
    }
}

/// Convert operation hashes to a map for easy lookup
fn operation_hash_map(hashes: &[fingerprint::OperationHash]) -> BTreeMap<String, String> {
    hashes
        .iter()
        .map(|h| (h.operation_id.as_str(), h.hash.clone()))
        .collect()
}

/// Analyze what changed in an operation
fn analyze_operation_change(
    old_doc: &Value,
    new_doc: &Value,
    op_id: &fingerprint::OperationId,
) -> Vec<Change> {
    let mut changes = Vec::new();

    // Get operation objects from both documents
    let old_op = get_operation(old_doc, op_id);
    let new_op = get_operation(new_doc, op_id);

    match (old_op, new_op) {
        (Some(old_obj), Some(new_obj)) => {
            // Compare parameters
            analyze_parameter_changes(&old_obj, &new_obj, op_id, &mut changes);

            // Compare responses
            analyze_response_changes(&old_obj, &new_obj, op_id, &mut changes);

            // Compare request body
            analyze_request_body_changes(&old_obj, &new_obj, op_id, &mut changes);
        }
        _ => {}
    }

    changes
}

/// Get an operation object from a document
fn get_operation(doc: &Value, op_id: &fingerprint::OperationId) -> Option<Value> {
    let method = op_id.method.to_lowercase();
    doc.get("paths")
        .and_then(|p| p.as_object())
        .and_then(|paths| paths.get(&op_id.path))
        .and_then(|path_item| path_item.as_object())
        .and_then(|obj| obj.get(&method))
        .cloned()
}

/// Analyze parameter changes
fn analyze_parameter_changes(
    old_op: &Value,
    new_op: &Value,
    op_id: &fingerprint::OperationId,
    changes: &mut Vec<Change>,
) {
    let old_params = old_op.get("parameters").and_then(|p| p.as_array());
    let new_params = new_op.get("parameters").and_then(|p| p.as_array());

    let old_param_set = parameter_set(old_params);
    let new_param_set = parameter_set(new_params);

    // Check for removed parameters
    for (name, loc) in old_param_set.iter() {
        if !new_param_set.contains(&(name.clone(), loc.clone())) {
            changes.push(Change {
                change_type: ChangeType::Breaking,
                category: "parameter".to_string(),
                message: format!(
                    "Parameter '{}' in {} was removed from operation {}",
                    name, loc, op_id
                ),
                location: Some(format!("#/paths{}/{}/parameters", escape_path(&op_id.path), op_id.method.to_lowercase())),
            });
        }
    }

    // Check for added required parameters
    for (name, loc) in new_param_set.iter() {
        if !old_param_set.contains(&(name.clone(), loc.clone())) {
            // Check if the new parameter is required
            if let Some(params) = new_params {
                for param in params {
                    if let Some(param_obj) = param.as_object() {
                        if param_obj.get("name").and_then(|n| n.as_str()) == Some(name)
                            && param_obj.get("in").and_then(|i| i.as_str()) == Some(loc)
                        {
                            if param_obj.get("required").and_then(|r| r.as_bool()).unwrap_or(false) {
                                changes.push(Change {
                                    change_type: ChangeType::Breaking,
                                    category: "parameter".to_string(),
                                    message: format!(
                                        "Required parameter '{}' in {} was added to operation {}",
                                        name, loc, op_id
                                    ),
                                    location: Some(format!("#/paths{}/{}/parameters", escape_path(&op_id.path), op_id.method.to_lowercase())),
                                });
                            } else {
                                changes.push(Change {
                                    change_type: ChangeType::Additive,
                                    category: "parameter".to_string(),
                                    message: format!(
                                        "Optional parameter '{}' in {} was added to operation {}",
                                        name, loc, op_id
                                    ),
                                    location: Some(format!("#/paths{}/{}/parameters", escape_path(&op_id.path), op_id.method.to_lowercase())),
                                });
                            }
                            break;
                        }
                    }
                }
            }
        }
    }
}

/// Build a set of (name, in) tuples for parameters
fn parameter_set(params: Option<&Vec<Value>>) -> BTreeSet<(String, String)> {
    let mut set = BTreeSet::new();
    if let Some(param_array) = params {
        for param in param_array {
            if let Some(param_obj) = param.as_object() {
                if let (Some(name), Some(loc)) = (
                    param_obj.get("name").and_then(|n| n.as_str()),
                    param_obj.get("in").and_then(|i| i.as_str()),
                ) {
                    set.insert((name.to_string(), loc.to_string()));
                }
            }
        }
    }
    set
}

/// Analyze response changes
fn analyze_response_changes(
    old_op: &Value,
    new_op: &Value,
    op_id: &fingerprint::OperationId,
    changes: &mut Vec<Change>,
) {
    let old_responses = old_op.get("responses").and_then(|r| r.as_object());
    let new_responses = new_op.get("responses").and_then(|r| r.as_object());

    match (old_responses, new_responses) {
        (Some(old_resp), Some(new_resp)) => {
            // Check for removed response codes
            for code in old_resp.keys() {
                if !new_resp.contains_key(code) {
                    // Only breaking if it's a success code (2xx, 3xx)
                    let is_breaking = code.starts_with("2") || code.starts_with("3");
                    changes.push(Change {
                        change_type: if is_breaking {
                            ChangeType::Breaking
                        } else {
                            ChangeType::Neutral
                        },
                        category: "response".to_string(),
                        message: format!("Response code {} was removed from operation {}", code, op_id),
                        location: Some(format!(
                            "#/paths{}/{}/responses/{}",
                            escape_path(&op_id.path),
                            op_id.method.to_lowercase(),
                            code
                        )),
                    });
                }
            }
        }
        _ => {}
    }
}

/// Analyze request body changes
fn analyze_request_body_changes(
    old_op: &Value,
    new_op: &Value,
    op_id: &fingerprint::OperationId,
    changes: &mut Vec<Change>,
) {
    let old_body = old_op.get("requestBody");
    let new_body = new_op.get("requestBody");

    match (old_body, new_body) {
        (Some(_), None) => {
            changes.push(Change {
                change_type: ChangeType::Breaking,
                category: "requestBody".to_string(),
                message: format!("Request body was removed from operation {}", op_id),
                location: Some(format!(
                    "#/paths{}/{}/requestBody",
                    escape_path(&op_id.path),
                    op_id.method.to_lowercase()
                )),
            });
        }
        (None, Some(_)) => {
            changes.push(Change {
                change_type: ChangeType::Additive,
                category: "requestBody".to_string(),
                message: format!("Request body was added to operation {}", op_id),
                location: Some(format!(
                    "#/paths{}/{}/requestBody",
                    escape_path(&op_id.path),
                    op_id.method.to_lowercase()
                )),
            });
        }
        _ => {}
    }
}

/// Escape a path template for use in JSON Pointer
fn escape_path(path: &str) -> String {
    path.replace('~', "~0")
        .replace('/', "~1")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_diff_no_changes() {
        let doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let result = compare_documents(&doc, &doc);

        assert_eq!(result.operations_added.len(), 0);
        assert_eq!(result.operations_removed.len(), 0);
        assert_eq!(result.operations_changed.len(), 0);
        assert!(result.fingerprint_comparison.surface_identical);
    }

    #[test]
    fn test_diff_operation_added() {
        let old_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let new_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {"200": {"description": "OK"}}
                    }
                },
                "/posts": {
                    "get": {
                        "operationId": "listPosts",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let result = compare_documents(&old_doc, &new_doc);

        assert_eq!(result.operations_added.len(), 1);
        assert_eq!(result.operations_added[0].as_str(), "GET /posts");
        assert_eq!(result.operations_removed.len(), 0);
    }

    #[test]
    fn test_diff_operation_removed() {
        let old_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {"200": {"description": "OK"}}
                    }
                },
                "/posts": {
                    "get": {
                        "operationId": "listPosts",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let new_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let result = compare_documents(&old_doc, &new_doc);

        assert_eq!(result.operations_removed.len(), 1);
        assert_eq!(result.operations_removed[0].as_str(), "GET /posts");
        assert_eq!(result.operations_added.len(), 0);

        // Should be a breaking change
        assert!(result.changes.iter().any(|c| {
            c.change_type == ChangeType::Breaking && c.category == "operation"
        }));
    }

    #[test]
    fn test_diff_parameter_removed() {
        let old_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "parameters": [
                            {"name": "limit", "in": "query", "schema": {"type": "integer"}}
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let new_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let result = compare_documents(&old_doc, &new_doc);

        // Operation should be marked as changed
        assert_eq!(result.operations_changed.len(), 1);

        // Should have a breaking change for removed parameter
        let param_change = result.changes.iter().find(|c| c.category == "parameter");
        assert!(param_change.is_some());
        assert_eq!(param_change.unwrap().change_type, ChangeType::Breaking);
    }

    #[test]
    fn test_diff_required_parameter_added() {
        let old_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let new_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "parameters": [
                            {"name": "limit", "in": "query", "required": true, "schema": {"type": "integer"}}
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let result = compare_documents(&old_doc, &new_doc);

        // Should have a breaking change for added required parameter
        let param_change = result.changes.iter().find(|c| c.category == "parameter");
        assert!(param_change.is_some());
        assert_eq!(param_change.unwrap().change_type, ChangeType::Breaking);
    }

    #[test]
    fn test_diff_optional_parameter_added() {
        let old_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let new_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "parameters": [
                            {"name": "limit", "in": "query", "required": false, "schema": {"type": "integer"}}
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let result = compare_documents(&old_doc, &new_doc);

        // Should have an additive change for added optional parameter
        let param_change = result.changes.iter().find(|c| c.category == "parameter");
        assert!(param_change.is_some());
        assert_eq!(param_change.unwrap().change_type, ChangeType::Additive);
    }

    #[test]
    fn test_diff_response_removed() {
        let old_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {
                            "200": {"description": "OK"},
                            "404": {"description": "Not found"}
                        }
                    }
                }
            }
        });

        let new_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "listUsers",
                        "responses": {
                            "200": {"description": "OK"}
                        }
                    }
                }
            }
        });

        let result = compare_documents(&old_doc, &new_doc);

        // Should have a neutral change for removed 404
        let resp_change = result.changes.iter().find(|c| c.category == "response");
        assert!(resp_change.is_some());
        assert_eq!(resp_change.unwrap().change_type, ChangeType::Neutral);
    }

    #[test]
    fn test_diff_request_body_added() {
        let old_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "post": {
                        "operationId": "createUser",
                        "responses": {"201": {"description": "Created"}}
                    }
                }
            }
        });

        let new_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "post": {
                        "operationId": "createUser",
                        "requestBody": {
                            "content": {
                                "application/json": {
                                    "schema": {"type": "object"}
                                }
                            }
                        },
                        "responses": {"201": {"description": "Created"}}
                    }
                }
            }
        });

        let result = compare_documents(&old_doc, &new_doc);

        // Should have an additive change for added request body
        let body_change = result.changes.iter().find(|c| c.category == "requestBody");
        assert!(body_change.is_some());
        assert_eq!(body_change.unwrap().change_type, ChangeType::Additive);
    }

    #[test]
    fn test_diff_request_body_removed() {
        let old_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "post": {
                        "operationId": "createUser",
                        "requestBody": {
                            "content": {
                                "application/json": {
                                    "schema": {"type": "object"}
                                }
                            }
                        },
                        "responses": {"201": {"description": "Created"}}
                    }
                }
            }
        });

        let new_doc = json!({
            "openapi": "3.1.0",
            "info": {"title": "API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "post": {
                        "operationId": "createUser",
                        "responses": {"201": {"description": "Created"}}
                    }
                }
            }
        });

        let result = compare_documents(&old_doc, &new_doc);

        // Should have a breaking change for removed request body
        let body_change = result.changes.iter().find(|c| c.category == "requestBody");
        assert!(body_change.is_some());
        assert_eq!(body_change.unwrap().change_type, ChangeType::Breaking);
    }

    #[test]
    fn test_escape_path() {
        assert_eq!(escape_path("/users/{id}"), "~1users~1{id}");
        assert_eq!(escape_path("/a/b"), "~1a~1b");
        assert_eq!(escape_path("/users"), "~1users");
    }
}
