//! HTTP proxy server for OpenAPI validation
//!
//! Provides forward and reverse proxy capabilities with real-time
//! request/response validation against OpenAPI specifications.

use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper::body::Incoming;
use hyper_util::rt::TokioIo;
use http_body_util::{Full, BodyExt};
use hyper::body::Bytes;
use serde_json::Value;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;

use crate::proxy::{BufferedBody, ProxyConfig, RequestValidator, ViolationsReporter, TrafficProfiler, CoverageReport};
use serde_json::json;
use std::collections::HashMap;

/// Validation proxy server
///
/// Implements HTTP/HTTPS proxy with request/response validation.
/// Supports both forward proxy (explicit configuration) and reverse proxy modes.
#[derive(Debug, Clone)]
pub struct ProxyServer {
    config: Arc<ProxyConfig>,
    validator: Option<Arc<RequestValidator>>,
    violations_reporter: Option<Arc<ViolationsReporter>>,
    profiler: Arc<TrafficProfiler>,
}

impl ProxyServer {
    /// Create a new proxy server with the given configuration
    pub fn new(config: ProxyConfig) -> Self {
        Self {
            config: Arc::new(config),
            validator: None,
            violations_reporter: None,
            profiler: Arc::new(TrafficProfiler::new()),
        }
    }

    /// Create a new proxy server with OpenAPI spec for validation
    pub fn with_spec(config: ProxyConfig, spec: Value) -> Result<Self, Box<dyn std::error::Error>> {
        let validator = RequestValidator::new(spec)?;
        Ok(Self {
            config: Arc::new(config),
            validator: Some(Arc::new(validator)),
            violations_reporter: None,
            profiler: Arc::new(TrafficProfiler::new()),
        })
    }

    /// Set or update the OpenAPI spec for validation
    pub fn set_spec(&mut self, spec: Value) -> Result<(), Box<dyn std::error::Error>> {
        self.validator = Some(Arc::new(RequestValidator::new(spec)?));
        Ok(())
    }

    /// Get a reference to the validator
    pub fn validator(&self) -> Option<&Arc<RequestValidator>> {
        self.validator.as_ref()
    }

    /// Set the violations reporter for logging validation violations
    pub fn set_violations_reporter(&mut self, reporter: Option<ViolationsReporter>) {
        self.violations_reporter = reporter.map(Arc::new);
    }

    /// Get a reference to the violations reporter
    pub fn violations_reporter(&self) -> Option<&Arc<ViolationsReporter>> {
        self.violations_reporter.as_ref()
    }

    /// Get a reference to the traffic profiler
    pub fn profiler(&self) -> &Arc<TrafficProfiler> {
        &self.profiler
    }

    /// Generate a coverage report comparing defined operations vs traffic
    pub fn coverage_report(&self) -> Result<CoverageReport, String> {
        let validator = self.validator.as_ref()
            .ok_or_else(|| "No validator configured".to_string())?;

        let analyzer = validator.coverage_analyzer();
        let traffic_profile = self.profiler.generate_profile();
        Ok(analyzer.analyze(&traffic_profile))
    }

    /// Generate coverage report as JSON
    pub fn coverage_report_json(&self) -> Result<String, String> {
        let validator = self.validator.as_ref()
            .ok_or_else(|| "No validator configured".to_string())?;

        let analyzer = validator.coverage_analyzer();
        let traffic_profile = self.profiler.generate_profile();
        analyzer.to_json(&traffic_profile).map_err(|e| e.to_string())
    }

    /// Start the proxy server
    ///
    /// Binds to the configured address and begins accepting connections.
    /// This is an async function that runs until the server is stopped.
    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        let addr: SocketAddr = self.config.bind_addr.parse()?;
        let listener = TcpListener::bind(addr).await?;

        println!("Proxy server listening on {}", addr);

        let validator = self.validator.clone();
        let violations_reporter = self.violations_reporter.clone();
        let enforce_mode = self.config.enforce_mode;
        let profiler = self.profiler.clone();

        loop {
            let (stream, _) = listener.accept().await?;
            let io = TokioIo::new(stream);

            let validator = validator.clone();
            let violations_reporter = violations_reporter.clone();
            let enforce_mode = enforce_mode;
            let profiler = profiler.clone();

            tokio::task::spawn(async move {
                let service = service_fn(move |req: Request<Incoming>| {
                    let validator = validator.clone();
                    let violations_reporter = violations_reporter.clone();
                    let enforce_mode = enforce_mode;
                    let profiler = profiler.clone();
                    async move {
                        // Validate the request if validator is configured
                        if let Some(v) = validator {
                            let result = v.validate_request(&req).await;

                            // Log violations if reporter is configured
                            if let Some(ref reporter) = violations_reporter {
                                if !result.is_valid {
                                    let _ = reporter.record_violations(&result.violations);
                                }
                            }

                            // Extract request metadata for profiling
                            let method = req.method().as_str();
                            let path = req.uri().path();
                            let query = req.uri().query();

                            // Parse query parameters for profiling
                            let empty_query_params = HashMap::new();
                            let query_params = query.and_then(|q| parse_query_params(q)).unwrap_or(HashMap::new());

                            // Extract content-type
                            let request_content_type = req.headers()
                                .get("content-type")
                                .and_then(|v| v.to_str().ok())
                                .map(|s| s.to_string());

                            // Determine operation ID and path template for profiling
                            let (operation_id, path_template, path_params) = match &result.match_result {
                                Some(Ok(match_result)) => {
                                    (
                                        match_result.operation_id.clone(),
                                        Some(match_result.path_template.clone()),
                                        &match_result.path_params
                                    )
                                }
                                _ => (None, None, &empty_query_params)
                            };

                            // Record in profiler (simulate 200 response for now)
                            profiler.record_request(
                                operation_id.as_deref(),
                                method,
                                path,
                                path_template.as_deref(),
                                200, // Will be updated when response validation is implemented
                                request_content_type.as_deref(),
                                Some("application/json"), // Default response
                                path_params,
                                &query_params,
                            );

                            if !result.is_valid {
                                // Determine response code based on enforce mode
                                let status_code = if enforce_mode { 503 } else { 400 };
                                let error_msg = if enforce_mode {
                                    "Service Not Compliant"
                                } else {
                                    "Request validation failed"
                                };

                                let error_body = serde_json::to_vec(&json!({
                                    "error": error_msg,
                                    "violations": result.violations.iter().map(|v| {
                                        json!({
                                            "type": v.violation_type.to_string(),
                                            "location": v.location,
                                            "rule_id": v.rule_id,
                                            "operation_id": v.operation_id,
                                            "sample": v.payload_sample,
                                        })
                                    }).collect::<Vec<_>>()
                                })).unwrap_or_default();

                                return Ok::<_, hyper::Error>(Response::builder()
                                    .status(status_code)
                                    .header("content-type", "application/json")
                                    .body(Full::new(Bytes::from(error_body)))
                                    .unwrap());
                            }

                            // TODO: Forward the request to the actual target (task 15B.3+)
                            // For now, just return 200 OK indicating validation passed
                            let success_body = serde_json::to_vec(&json!({
                                "status": "validated",
                                "operation_id": result.match_result
                                    .and_then(|r| r.ok())
                                    .and_then(|r| r.operation_id),
                            })).unwrap_or_default();

                            return Ok::<_, hyper::Error>(Response::builder()
                                .status(200)
                                .header("content-type", "application/json")
                                .body(Full::new(Bytes::from(success_body)))
                                .unwrap());
                        }

                        // No validator configured - return 501
                        Ok::<_, hyper::Error>(Response::new(Full::new(Bytes::from(
                            "Proxy validation not configured",
                        ))))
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

    /// Buffer a request body for validation
    ///
    /// Reads the entire request body into memory or spills to disk
    /// based on the configured max_buffer_size.
    pub async fn buffer_request_body(
        &self,
        mut req: Request<Incoming>,
    ) -> Result<BufferedBody, Box<dyn std::error::Error>> {
        let max_size = self.config.max_buffer_size;

        // Collect the entire body
        let whole_body = req.body_mut().collect().await?.to_bytes();

        Ok(BufferedBody::from_bytes(whole_body, max_size))
    }

    /// Buffer a response body for validation
    ///
    /// Reads the entire response body into memory or spills to disk
    /// based on the configured max_buffer_size.
    pub async fn buffer_response_body(
        &self,
        mut resp: Response<Incoming>,
    ) -> Result<BufferedBody, Box<dyn std::error::Error>> {
        let max_size = self.config.max_buffer_size;

        // Collect the entire body
        let whole_body = resp.body_mut().collect().await?.to_bytes();

        Ok(BufferedBody::from_bytes(whole_body, max_size))
    }
}

/// Parse query parameters from URI query string
fn parse_query_params(query: &str) -> Option<HashMap<String, String>> {
    let mut params = HashMap::new();

    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let mut parts = pair.splitn(2, '=');
        let key = parts.next()?;
        if key.is_empty() {
            continue;
        }
        let value = parts.next().unwrap_or("");

        // URL decode the key and value
        let key = url_decode(key);
        let value = url_decode(value);

        params.insert(key, value);
    }

    Some(params)
}

/// Simple URL decoding
fn url_decode(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '%' {
            let hex1 = chars.next();
            let hex2 = chars.next();

            if let (Some(h1), Some(h2)) = (hex1, hex2) {
                if let (Some(d1), Some(d2)) = (h1.to_digit(16), h2.to_digit(16)) {
                    let byte = (d1 * 16 + d2) as u8;
                    if let Ok(decoded) = std::str::from_utf8(&[byte]) {
                        result.push_str(decoded);
                    }
                }
            }
        } else if c == '+' {
            result.push(' ');
        } else {
            result.push(c);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_proxy_config_default_has_enforce_disabled() {
        let config = ProxyConfig::default();
        assert!(!config.enforce_mode, "Default enforce_mode should be false");
    }

    #[test]
    fn test_proxy_config_with_enforce_enabled() {
        let config = ProxyConfig {
            bind_addr: "127.0.0.1:8080".to_string(),
            max_buffer_size: 10 * 1024 * 1024,
            enforce_mode: true,
        };
        assert!(config.enforce_mode, "enforce_mode should be true when set");
    }

    #[test]
    fn test_proxy_config_with_enforce_disabled() {
        let config = ProxyConfig {
            bind_addr: "127.0.0.1:8080".to_string(),
            max_buffer_size: 10 * 1024 * 1024,
            enforce_mode: false,
        };
        assert!(!config.enforce_mode, "enforce_mode should be false when set");
    }

    #[test]
    fn test_proxy_server_creation_with_enforce_mode() {
        let config = ProxyConfig {
            bind_addr: "127.0.0.1:8081".to_string(),
            max_buffer_size: 5 * 1024 * 1024,
            enforce_mode: true,
        };
        let server = ProxyServer::new(config);
        assert!(server.config.enforce_mode, "Server should inherit enforce_mode from config");
    }

    #[test]
    fn test_proxy_server_without_validator() {
        let config = ProxyConfig::default();
        let server = ProxyServer::new(config);
        assert!(server.validator().is_none(), "Server without spec should have no validator");
        assert!(!server.config.enforce_mode, "Default enforce_mode should be false");
    }
}
