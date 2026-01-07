//! Mock HTTP server implementation
//!
//! Provides an in-process HTTP server that serves mock responses
//! based on OpenAPI specifications.

use super::{config::MockServerConfig, response::{extract_responses, ResponseInfo}, MockError};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response, Method};
use hyper::body::Incoming;
use hyper_util::rt::TokioIo;
use http_body_util::Full;
use hyper::body::Bytes;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::net::TcpListener;

/// Mock HTTP server
#[derive(Debug, Clone)]
pub struct MockServer {
    /// OpenAPI specification
    spec: Value,
    /// Server configuration
    config: MockServerConfig,
    /// Path templates extracted from spec
    endpoints: Vec<MockEndpoint>,
}

/// A mock endpoint extracted from the OpenAPI spec
#[derive(Debug, Clone)]
pub struct MockEndpoint {
    /// HTTP method (lowercase)
    pub method: String,
    /// Path template (e.g., "/users/{id}")
    pub path_template: String,
    /// Path segments for matching
    pub segments: Vec<PathSegment>,
    /// Available responses for this endpoint
    pub responses: HashMap<String, ResponseInfo>,
    /// Operation object from spec
    pub operation: Value,
}

/// A segment in a path template
#[derive(Debug, Clone, PartialEq)]
pub enum PathSegment {
    /// Literal segment (e.g., "users")
    Literal(String),
    /// Parameter segment (e.g., "{id}")
    Parameter(String),
}

impl MockServer {
    /// Create a new mock server from an OpenAPI spec
    pub fn new(spec: Value, config: MockServerConfig) -> Result<Self, MockError> {
        // Validate that it's an OpenAPI spec
        let oas_version = spec.get("openapi")
            .or_else(|| spec.get("swagger"))
            .and_then(|v| v.as_str())
            .ok_or_else(|| MockError::InvalidSpec("Missing openapi/swagger version".to_string()))?;

        if !oas_version.starts_with("3.") {
            return Err(MockError::InvalidSpec(format!(
                "OpenAPI version {} not supported (only 3.x is supported)",
                oas_version
            )));
        }

        let endpoints = Self::extract_endpoints(&spec)?;

        Ok(Self {
            spec,
            config,
            endpoints,
        })
    }

    /// Extract all endpoints from the OpenAPI spec
    fn extract_endpoints(spec: &Value) -> Result<Vec<MockEndpoint>, MockError> {
        let paths = spec.get("paths")
            .and_then(|p| p.as_object())
            .ok_or_else(|| MockError::InvalidSpec("Missing 'paths' object".to_string()))?;

        let mut endpoints = Vec::new();

        for (path_template, path_item) in paths {
            // Skip $ref and other non-object values
            let path_obj = path_item.as_object()
                .ok_or_else(|| MockError::InvalidSpec(format!("Invalid path item: {}", path_template)))?;

            // Parse path template into segments
            let segments = parse_path_template(path_template)?;

            // Extract HTTP methods
            for (method_key, operation) in path_obj {
                match method_key.as_str() {
                    // HTTP methods
                    "get" | "post" | "put" | "delete" | "patch" | "options" | "head" | "trace" | "connect" => {
                        let responses = extract_responses(operation);
                        endpoints.push(MockEndpoint {
                            method: method_key.clone(),
                            path_template: path_template.clone(),
                            segments: segments.clone(),
                            responses,
                            operation: operation.clone(),
                        });
                    }
                    // Skip non-method fields
                    _ => continue,
                }
            }
        }

        Ok(endpoints)
    }

    /// Start the mock server
    ///
    /// This is an async function that runs until the server is stopped.
    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        let addr = self.config.bind_addr()?;
        let listener = TcpListener::bind(addr).await?;

        println!("Mock server listening on http://{}", addr);
        println!("OpenAPI spec: {}", self.config.spec_path);
        println!("Response strategy: {:?}", self.config.response_strategy);
        println!();
        println!("Available endpoints:");
        for endpoint in &self.endpoints {
            println!("  {} {}", endpoint.method.to_uppercase(), endpoint.path_template);
        }
        println!();
        println!("Press Ctrl+C to stop the server");

        let endpoints = Arc::new(self.endpoints.clone());
        let strategy = self.config.response_strategy;
        let cors = self.config.cors;

        loop {
            let (stream, _) = listener.accept().await?;
            let io = TokioIo::new(stream);

            let endpoints = Arc::clone(&endpoints);
            let strategy = strategy;
            let cors = cors;

            tokio::task::spawn(async move {
                let service = service_fn(move |req: Request<Incoming>| {
                    let endpoints = Arc::clone(&endpoints);
                    let strategy = strategy;
                    let cors = cors;
                    async move {
                        handle_request(req, &endpoints, strategy, cors).await
                    }
                });

                if let Err(err) = http1::Builder::new()
                    .serve_connection(io, service)
                    .await
                {
                    eprintln!("Error serving connection: {:?}", err);
                }
            });
        }
    }

    /// Get a list of all available endpoints
    pub fn endpoints(&self) -> &[MockEndpoint] {
        &self.endpoints
    }
}

/// Handle an incoming HTTP request
async fn handle_request(
    req: Request<Incoming>,
    endpoints: &[MockEndpoint],
    strategy: super::config::ResponseStrategy,
    cors: bool,
) -> Result<Response<Full<Bytes>>, hyper::Error> {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let query = req.uri().query().map(|q| q.to_string());

    // Log the request
    println!("{} {}{}", method, path, query.as_ref().map(|q| format!("?{}", q)).unwrap_or_default());

    // Try to find a matching endpoint
    let match_result = match_endpoint(&method, &path, endpoints);

    let default_response = ResponseInfo {
        status: 200,
        content_type: Some("application/json".to_string()),
        example: None,
        schema: None,
    };

    let (status, body) = match match_result {
        Some((endpoint, _params)) => {
            // Use the first successful response (usually 200, 201, etc.)
            let response = endpoint.responses.values()
                .find(|r| r.status >= 200 && r.status < 300)
                .or_else(|| endpoint.responses.values().next())
                .unwrap_or(&default_response);

            let generator = response.to_generator(strategy);
            let gen_body = generator.generate_body();
            let gen_status = generator.status();

            println!("  -> {} {}", gen_status, endpoint.path_template);

            (gen_status, gen_body)
        }
        None => {
            println!("  -> 404 Not Found");
            (404, json!({ "error": "Not found", "path": path }))
        }
    };

    // Build response
    let mut builder = Response::builder().status(status);

    // Add headers
    builder = builder.header("content-type", "application/json");

    if cors {
        builder = builder.header("access-control-allow-origin", "*");
        builder = builder.header("access-control-allow-methods", "GET, POST, PUT, DELETE, PATCH, OPTIONS");
        builder = builder.header("access-control-allow-headers", "Content-Type, Authorization");
        builder = builder.header("access-control-max-age", "86400");
    }

    // Handle OPTIONS preflight
    if method == Method::OPTIONS {
        let response = builder
            .status(204)
            .body(Full::new(Bytes::new()))
            .unwrap();
        return Ok(response);
    }

    let body_bytes = serde_json::to_vec_pretty(&body)
        .unwrap_or_else(|_| b"{}".to_vec());

    let response = builder
        .body(Full::new(Bytes::from(body_bytes)))
        .unwrap();

    Ok(response)
}

/// Match a request to an endpoint
fn match_endpoint<'a>(
    method: &Method,
    path: &str,
    endpoints: &'a [MockEndpoint],
) -> Option<(&'a MockEndpoint, HashMap<String, String>)> {
    let method_str = method.to_string().to_lowercase();
    let path_segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    // Find matching endpoints
    for endpoint in endpoints {
        if endpoint.method != method_str {
            continue;
        }

        if let Some(params) = match_path_segments(&path_segments, &endpoint.segments) {
            return Some((endpoint, params));
        }
    }

    None
}

/// Parse a path template string into segments
fn parse_path_template(template: &str) -> Result<Vec<PathSegment>, MockError> {
    let mut segments = Vec::new();

    for part in template.split('/') {
        if part.is_empty() {
            continue;
        }

        if part.starts_with('{') && part.ends_with('}') {
            // Parameter segment
            let param_name = &part[1..part.len()-1];
            if param_name.is_empty() {
                return Err(MockError::InvalidSpec(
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
    use super::super::config::ResponseStrategy;

    fn create_test_spec() -> Value {
        json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "responses": {
                            "200": {
                                "content": {
                                    "application/json": {
                                        "example": [{"id": 1, "name": "Alice"}]
                                    }
                                }
                            }
                        }
                    }
                },
                "/users/{id}": {
                    "get": {
                        "operationId": "getUserById",
                        "parameters": [
                            {"name": "id", "in": "path", "required": true}
                        ],
                        "responses": {
                            "200": {
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "type": "object",
                                            "properties": {
                                                "id": {"type": "integer"},
                                                "name": {"type": "string"}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        })
    }

    #[test]
    fn test_mock_server_creation() {
        let spec = create_test_spec();
        let config = MockServerConfig::new("test.yaml".to_string());
        let server = MockServer::new(spec, config).unwrap();

        assert_eq!(server.endpoints().len(), 2);
    }

    #[test]
    fn test_parse_path_template() {
        let segments = parse_path_template("/users/{id}").unwrap();
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0], PathSegment::Literal("users".to_string()));
        assert_eq!(segments[1], PathSegment::Parameter("id".to_string()));
    }

    #[test]
    fn test_match_path_segments_exact() {
        let template = vec![
            PathSegment::Literal("users".to_string()),
        ];
        let request = vec!["users"];

        let result = match_path_segments(&request, &template);
        assert!(result.is_some());
        assert!(result.unwrap().is_empty());
    }

    #[test]
    fn test_match_path_segments_with_param() {
        let template = vec![
            PathSegment::Literal("users".to_string()),
            PathSegment::Parameter("id".to_string()),
        ];
        let request = vec!["users", "123"];

        let result = match_path_segments(&request, &template);
        assert!(result.is_some());
        let params = result.unwrap();
        assert_eq!(params.get("id"), Some(&"123".to_string()));
    }

    #[test]
    fn test_match_path_segments_no_match() {
        let template = vec![
            PathSegment::Literal("users".to_string()),
            PathSegment::Parameter("id".to_string()),
        ];
        let request = vec!["posts", "123"];

        let result = match_path_segments(&request, &template);
        assert!(result.is_none());
    }
}
