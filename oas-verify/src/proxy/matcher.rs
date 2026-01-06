//! Operation matching logic
//!
//! Maps HTTP requests (method + path + parameters) to OpenAPI operationIds.
//! Handles path templates like `/users/{id}` and query parameter disambiguation.

use hyper::Method;
use serde_json::Value;
use std::collections::HashMap;
use thiserror::Error;

/// Error type for operation matching
#[derive(Debug, Error)]
pub enum MatchError {
    #[error("No matching operation found for {method} {path}")]
    NoMatchFound { method: String, path: String },

    #[error("Multiple operations match {method} {path} - use query parameters to disambiguate")]
    AmbiguousMatch { method: String, path: String },

    #[error("Invalid OpenAPI spec: missing 'paths' object")]
    MissingPaths,

    #[error("Invalid path template: {0}")]
    InvalidPathTemplate(String),
}

/// Result of matching a request to an operation
#[derive(Debug, Clone)]
pub struct MatchResult {
    /// The matched operationId (if present in spec)
    pub operation_id: Option<String>,
    /// The path template that matched (e.g., "/users/{id}")
    pub path_template: String,
    /// The HTTP method (lowercase, e.g., "get", "post")
    pub method: String,
    /// Extracted path parameters (e.g., {"id": "123"})
    pub path_params: HashMap<String, String>,
    /// The operation object from the spec
    pub operation: Value,
}

/// Operation matcher for OpenAPI specs
///
/// Matches HTTP requests to OpenAPI operations by:
/// 1. Exact path match
/// 2. Path template match (e.g., `/users/{id}`)
/// 3. Query parameter disambiguation (if multiple templates match)
#[derive(Debug, Clone)]
pub struct OperationMatcher {
    /// Parsed OpenAPI spec
    spec: Value,
    /// Cached path templates extracted from spec
    path_templates: Vec<PathTemplate>,
}

/// A parsed path template from the OpenAPI spec
#[derive(Debug, Clone)]
pub struct PathTemplate {
    /// Original path template string (e.g., "/users/{id}")
    pub template: String,
    /// Segments of the path (e.g., ["users", "{id}"])
    pub segments: Vec<PathSegment>,
    /// Available HTTP methods on this path
    pub methods: HashMap<String, Value>,
}

/// A segment in a path template
#[derive(Debug, Clone, PartialEq)]
pub enum PathSegment {
    /// Literal segment (e.g., "users")
    Literal(String),
    /// Parameter segment (e.g., "{id}")
    Parameter(String),
}

impl OperationMatcher {
    /// Create a new operation matcher from an OpenAPI spec
    pub fn new(spec: Value) -> Result<Self, MatchError> {
        let paths = spec.get("paths")
            .and_then(|p| p.as_object())
            .ok_or(MatchError::MissingPaths)?;

        let mut path_templates = Vec::new();

        for (path_template, path_item) in paths {
            let segments = parse_path_template(path_template)?;

            let mut methods = HashMap::new();
            let empty_map = serde_json::Map::new();
            let path_obj = path_item.as_object().unwrap_or(&empty_map);

            // Extract HTTP methods (get, post, put, delete, etc.)
            for (key, value) in path_obj {
                match key.as_str() {
                    // Standard HTTP methods
                    "get" | "post" | "put" | "delete" | "patch" | "options" | "head" | "trace"
                    // Extended methods
                    | "connect" => {
                        methods.insert(key.clone(), value.clone());
                    }
                    // $ref and other fields are not methods
                    _ => continue,
                }
            }

            path_templates.push(PathTemplate {
                template: path_template.clone(),
                segments,
                methods,
            });
        }

        Ok(Self {
            spec,
            path_templates,
        })
    }

    /// Match a request to an operation
    ///
    /// # Arguments
    /// * `method` - HTTP method
    /// * `path` - Request path (e.g., "/users/123")
    /// * `query_params` - Query parameters for disambiguation (optional)
    ///
    /// # Returns
    /// A `MatchResult` containing the operationId and extracted path parameters
    pub fn match_request(
        &self,
        method: &Method,
        path: &str,
        query_params: Option<&HashMap<String, String>>,
    ) -> Result<MatchResult, MatchError> {
        let method_str = method.to_string().to_lowercase();
        let path_segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

        // Find all matching path templates
        let mut matches = Vec::new();

        for template in &self.path_templates {
            // Check if method exists for this path
            if !template.methods.contains_key(&method_str) {
                continue;
            }

            // Try to match path segments
            if let Some(params) = match_path_segments(&path_segments, &template.segments) {
                matches.push((template, params));
            }
        }

        // Handle match results
        match matches.len() {
            0 => Err(MatchError::NoMatchFound {
                method: method_str,
                path: path.to_string(),
            }),
            1 => {
                let (template, path_params) = matches.into_iter().next().unwrap();
                let operation = template.methods.get(&method_str).unwrap().clone();

                // Extract operationId if present
                let operation_id = operation.get("operationId")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());

                Ok(MatchResult {
                    operation_id,
                    path_template: template.template.clone(),
                    method: method_str,
                    path_params,
                    operation,
                })
            }
            _ => {
                // Multiple matches - try to disambiguate with query params
                if let Some(params) = query_params {
                    // Use query parameters to disambiguate
                    // This is a simplified implementation - full spec would check
                    // operation parameter definitions
                    let filtered: Vec<_> = matches.into_iter()
                        .filter(|(template, _)| {
                            // Check if any query param matches a parameter in the operation
                            if let Some(op) = template.methods.get(&method_str) {
                                if let Some(params_arr) = op.get("parameters").and_then(|p| p.as_array()) {
                                    return params_arr.iter().any(|param| {
                                        if let Some(param_name) = param.get("name").and_then(|n| n.as_str()) {
                                            if let Some(param_in) = param.get("in").and_then(|i| i.as_str()) {
                                                return param_in == "query" && params.contains_key(param_name);
                                            }
                                        }
                                        false
                                    });
                                }
                            }
                            false
                        })
                        .collect();

                    if filtered.len() == 1 {
                        let (template, path_params) = filtered.into_iter().next().unwrap();
                        let operation = template.methods.get(&method_str).unwrap().clone();

                        let operation_id = operation.get("operationId")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string());

                        return Ok(MatchResult {
                            operation_id,
                            path_template: template.template.clone(),
                            method: method_str,
                            path_params,
                            operation,
                        });
                    }
                }

                Err(MatchError::AmbiguousMatch {
                    method: method_str,
                    path: path.to_string(),
                })
            }
        }
    }

    /// Get all path templates for debugging
    pub fn path_templates(&self) -> &[PathTemplate] {
        &self.path_templates
    }
}

/// Parse a path template string into segments
fn parse_path_template(template: &str) -> Result<Vec<PathSegment>, MatchError> {
    let mut segments = Vec::new();

    for part in template.split('/') {
        if part.is_empty() {
            continue;
        }

        if part.starts_with('{') && part.ends_with('}') {
            // Parameter segment
            let param_name = &part[1..part.len()-1];
            if param_name.is_empty() {
                return Err(MatchError::InvalidPathTemplate(
                    format!("Empty parameter in template: {}", template)
                ));
            }
            segments.push(PathSegment::Parameter(param_name.to_string()));
        } else {
            // Literal segment
            segments.push(PathSegment::Literal(part.to_string()));
        }
    }

    Ok(segments)
}

/// Match request path segments against a template
///
/// Returns `Some(params)` if match succeeds with extracted parameters,
/// or `None` if segments don't match.
fn match_path_segments(
    request_segs: &[&str],
    template_segs: &[PathSegment],
) -> Option<HashMap<String, String>> {
    if request_segs.len() != template_segs.len() {
        return None;
    }

    let mut params = HashMap::new();

    for (req_seg, template_seg) in request_segs.iter().zip(template_segs.iter()) {
        match template_seg {
            PathSegment::Literal(lit) => {
                if req_seg != lit {
                    return None;
                }
            }
            PathSegment::Parameter(param_name) => {
                params.insert(param_name.clone(), req_seg.to_string());
            }
        }
    }

    Some(params)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn create_test_spec() -> Value {
        json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "parameters": [
                            {"name": "limit", "in": "query"},
                            {"name": "offset", "in": "query"}
                        ],
                        "responses": {"200": {"description": "OK"}}
                    },
                    "post": {
                        "operationId": "createUser",
                        "responses": {"201": {"description": "Created"}}
                    }
                },
                "/users/{id}": {
                    "get": {
                        "operationId": "getUserById",
                        "parameters": [
                            {"name": "id", "in": "path", "required": true}
                        ],
                        "responses": {"200": {"description": "OK"}}
                    },
                    "put": {
                        "operationId": "updateUser",
                        "parameters": [
                            {"name": "id", "in": "path", "required": true}
                        ],
                        "responses": {"200": {"description": "OK"}}
                    },
                    "delete": {
                        "operationId": "deleteUser",
                        "parameters": [
                            {"name": "id", "in": "path", "required": true}
                        ],
                        "responses": {"204": {"description": "No Content"}}
                    }
                },
                "/users/{id}/posts/{postId}": {
                    "get": {
                        "operationId": "getUserPost",
                        "parameters": [
                            {"name": "id", "in": "path", "required": true},
                            {"name": "postId", "in": "path", "required": true}
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                },
                "/search": {
                    "get": {
                        "operationId": "search",
                        "parameters": [
                            {"name": "q", "in": "query", "required": true}
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        })
    }

    #[test]
    fn test_exact_path_match() {
        let spec = create_test_spec();
        let matcher = OperationMatcher::new(spec).unwrap();

        let result = matcher.match_request(
            &Method::GET,
            "/users",
            None,
        ).unwrap();

        assert_eq!(result.operation_id, Some("getUsers".to_string()));
        assert_eq!(result.path_template, "/users");
        assert_eq!(result.method, "get");
        assert!(result.path_params.is_empty());
    }

    #[test]
    fn test_path_parameter_extraction() {
        let spec = create_test_spec();
        let matcher = OperationMatcher::new(spec).unwrap();

        let result = matcher.match_request(
            &Method::GET,
            "/users/123",
            None,
        ).unwrap();

        assert_eq!(result.operation_id, Some("getUserById".to_string()));
        assert_eq!(result.path_template, "/users/{id}");
        assert_eq!(result.method, "get");
        assert_eq!(result.path_params.get("id"), Some(&"123".to_string()));
    }

    #[test]
    fn test_multiple_path_parameters() {
        let spec = create_test_spec();
        let matcher = OperationMatcher::new(spec).unwrap();

        let result = matcher.match_request(
            &Method::GET,
            "/users/456/posts/789",
            None,
        ).unwrap();

        assert_eq!(result.operation_id, Some("getUserPost".to_string()));
        assert_eq!(result.path_template, "/users/{id}/posts/{postId}");
        assert_eq!(result.path_params.get("id"), Some(&"456".to_string()));
        assert_eq!(result.path_params.get("postId"), Some(&"789".to_string()));
    }

    #[test]
    fn test_method_matching() {
        let spec = create_test_spec();
        let matcher = OperationMatcher::new(spec).unwrap();

        // POST /users
        let result = matcher.match_request(
            &Method::POST,
            "/users",
            None,
        ).unwrap();
        assert_eq!(result.operation_id, Some("createUser".to_string()));

        // PUT /users/123
        let result = matcher.match_request(
            &Method::PUT,
            "/users/123",
            None,
        ).unwrap();
        assert_eq!(result.operation_id, Some("updateUser".to_string()));

        // DELETE /users/123
        let result = matcher.match_request(
            &Method::DELETE,
            "/users/123",
            None,
        ).unwrap();
        assert_eq!(result.operation_id, Some("deleteUser".to_string()));
    }

    #[test]
    fn test_no_match_found() {
        let spec = create_test_spec();
        let matcher = OperationMatcher::new(spec).unwrap();

        let result = matcher.match_request(
            &Method::GET,
            "/nonexistent",
            None,
        );

        assert!(matches!(result, Err(MatchError::NoMatchFound { .. })));
    }

    #[test]
    fn test_method_not_allowed() {
        let spec = create_test_spec();
        let matcher = OperationMatcher::new(spec).unwrap();

        let result = matcher.match_request(
            &Method::PATCH,
            "/users",
            None,
        );

        assert!(matches!(result, Err(MatchError::NoMatchFound { .. })));
    }

    #[test]
    fn test_parse_path_template() {
        let segments = parse_path_template("/users/{id}").unwrap();
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0], PathSegment::Literal("users".to_string()));
        assert_eq!(segments[1], PathSegment::Parameter("id".to_string()));

        let segments = parse_path_template("/users/{id}/posts/{postId}").unwrap();
        assert_eq!(segments.len(), 4);
        assert_eq!(segments[0], PathSegment::Literal("users".to_string()));
        assert_eq!(segments[1], PathSegment::Parameter("id".to_string()));
        assert_eq!(segments[2], PathSegment::Literal("posts".to_string()));
        assert_eq!(segments[3], PathSegment::Parameter("postId".to_string()));
    }

    #[test]
    fn test_match_without_operation_id() {
        let spec = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test", "version": "1.0.0"},
            "paths": {
                "/health": {
                    "get": {
                        "summary": "Health check",
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        });

        let matcher = OperationMatcher::new(spec).unwrap();
        let result = matcher.match_request(&Method::GET, "/health", None).unwrap();

        assert_eq!(result.operation_id, None);
        assert_eq!(result.path_template, "/health");
    }

    #[test]
    fn test_trailing_slash_handling() {
        let spec = create_test_spec();
        let matcher = OperationMatcher::new(spec).unwrap();

        // With trailing slash (should still match)
        let result = matcher.match_request(
            &Method::GET,
            "/users/",
            None,
        );

        // Our implementation normalizes paths, so trailing slash should work
        assert!(result.is_ok());
    }

    #[test]
    fn test_invalid_path_template() {
        let result = parse_path_template("/users/{}/");
        assert!(matches!(result, Err(MatchError::InvalidPathTemplate(_))));
    }
}
