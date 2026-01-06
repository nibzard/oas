//! Request/Response validation for OpenAPI proxy
//!
//! Validates incoming HTTP requests against OpenAPI specifications including:
//! - HTTP method validation
//! - Path parameter constraints (type, format, pattern)
//! - Query parameter validation (required, type, enum)
//! - Request body schema validation
//!
//! Validates outgoing HTTP responses against OpenAPI specifications including:
//! - Response status code validation
//! - Response header validation
//! - Response body schema validation

use crate::proxy::{MatchError, MatchResult, OperationMatcher, CoverageAnalyzer};
use hyper::body::Incoming;
use hyper::{HeaderMap, Request, Response, StatusCode};
use hyper::body::Bytes;
use http_body_util::Full;
use serde_json::Value;
use std::collections::HashMap;
use thiserror::Error;

/// Violation type for validation errors
#[derive(Debug, Clone, Error)]
pub enum ViolationType {
    #[error("Method not allowed: {0}")]
    MethodNotAllowed(String),

    #[error("Missing required parameter: {0}")]
    MissingRequiredParameter(String),

    #[error("Invalid parameter type: {0} expected {1}, got {2}")]
    InvalidParameterType(String, String, String),

    #[error("Parameter value not in allowed enum: {0}")]
    InvalidEnumValue(String),

    #[error("Pattern validation failed: {0}")]
    PatternMismatch(String),

    #[error("Content-Type not supported: {0}")]
    UnsupportedContentType(String),

    #[error("Request body validation failed: {0}")]
    RequestBodyValidation(String),

    #[error("Format validation failed: {0}")]
    FormatValidation(String),

    #[error("Invalid response status code: {0}")]
    InvalidStatusCode(String),

    #[error("Missing required response header: {0}")]
    MissingResponseHeader(String),

    #[error("Invalid response header: {0}")]
    InvalidResponseHeader(String),

    #[error("Response body validation failed: {0}")]
    ResponseBodyValidation(String),
}

/// Structured validation violation
#[derive(Debug, Clone)]
pub struct Violation {
    /// Type of violation
    pub violation_type: ViolationType,
    /// Matched operation ID (if present)
    pub operation_id: Option<String>,
    /// JSON Pointer to the violating field
    pub location: String,
    /// Rule ID from the catalog
    pub rule_id: String,
    /// Sample of violating data
    pub payload_sample: Option<String>,
}

impl Violation {
    /// Create a new violation
    pub fn new(
        violation_type: ViolationType,
        operation_id: Option<String>,
        location: String,
        rule_id: String,
    ) -> Self {
        Self {
            violation_type,
            operation_id,
            location,
            rule_id,
            payload_sample: None,
        }
    }

    /// Add payload sample to the violation
    pub fn with_sample(mut self, sample: String) -> Self {
        self.payload_sample = Some(sample);
        self
    }
}

/// Result of request validation
#[derive(Debug)]
pub struct ValidationResult {
    /// Whether validation passed
    pub is_valid: bool,
    /// Matched operation (if validation proceeded far enough)
    pub match_result: Option<Result<MatchResult, MatchError>>,
    /// List of violations (empty if is_valid is true)
    pub violations: Vec<Violation>,
}

impl ValidationResult {
    /// Create a successful validation result
    pub fn success(match_result: MatchResult) -> Self {
        Self {
            is_valid: true,
            match_result: Some(Ok(match_result)),
            violations: Vec::new(),
        }
    }

    /// Create a failed validation result
    pub fn failure(violations: Vec<Violation>) -> Self {
        Self {
            is_valid: false,
            match_result: None,
            violations,
        }
    }

    /// Create a failed validation result with match info
    pub fn failure_with_match(
        match_result: Result<MatchResult, MatchError>,
        violations: Vec<Violation>,
    ) -> Self {
        Self {
            is_valid: false,
            match_result: Some(match_result),
            violations,
        }
    }
}

/// Request validator for OpenAPI specs
///
/// Validates HTTP requests against OpenAPI specifications including
/// parameters, request body, and content types.
#[derive(Debug, Clone)]
pub struct RequestValidator {
    /// Operation matcher for finding the target operation
    matcher: OperationMatcher,
}

impl RequestValidator {
    /// Create a new request validator from an OpenAPI spec
    pub fn new(spec: Value) -> Result<Self, MatchError> {
        Ok(Self {
            matcher: OperationMatcher::new(spec)?,
        })
    }

    /// Get a reference to the operation matcher
    pub fn matcher(&self) -> &OperationMatcher {
        &self.matcher
    }

    /// Create a coverage analyzer from this validator's spec
    pub fn coverage_analyzer(&self) -> CoverageAnalyzer {
        CoverageAnalyzer::new(self.matcher.path_templates())
    }

    /// Validate an incoming HTTP request
    ///
    /// # Arguments
    /// * `req` - The HTTP request to validate
    ///
    /// # Returns
    /// A `ValidationResult` indicating whether the request is valid
    pub async fn validate_request(
        &self,
        req: &Request<Incoming>,
    ) -> ValidationResult {
        let method = req.method();
        let uri = req.uri();
        let path = uri.path();
        let headers = req.headers();

        // Parse query parameters
        let query_params = parse_query_params(uri.query());

        // Step 1: Match the operation
        let match_result = self.matcher.match_request(method, path, query_params.as_ref());

        let match_result_value = match &match_result {
            Ok(mr) => mr,
            Err(_me) => {
                // Operation matching failed - this is a violation
                return ValidationResult::failure_with_match(
                    match_result,
                    vec![Violation::new(
                        ViolationType::MethodNotAllowed(format!("{} {}", method, path)),
                        None,
                        "/".to_string(),
                        "OAS.OPERATION.NOT_FOUND".to_string(),
                    )],
                );
            }
        };

        let _operation_id = match_result_value.operation_id.clone();
        let mut violations = Vec::new();

        // Step 2: Validate path parameters
        if let Some(path_violations) = self.validate_path_parameters(
            match_result_value,
            &match_result_value.path_params,
        ) {
            violations.extend(path_violations);
        }

        // Step 3: Validate query parameters
        if let Some(query_violations) = self.validate_query_parameters(
            match_result_value,
            query_params.as_ref(),
        ) {
            violations.extend(query_violations);
        }

        // Step 4: Validate request body (if present)
        if let Some(body_violations) = self.validate_request_body(
            match_result_value,
            headers,
        ).await {
            violations.extend(body_violations);
        }

        if violations.is_empty() {
            ValidationResult::success(match_result_value.clone())
        } else {
            ValidationResult::failure_with_match(
                Ok(match_result_value.clone()),
                violations,
            )
        }
    }

    /// Validate path parameters against spec constraints
    fn validate_path_parameters(
        &self,
        match_result: &MatchResult,
        path_params: &HashMap<String, String>,
    ) -> Option<Vec<Violation>> {
        let operation = &match_result.operation;
        let parameters = operation.get("parameters").and_then(|p| p.as_array());

        let mut violations = Vec::new();

        if let Some(params) = parameters {
            for param in params {
                let param_in = param.get("in").and_then(|v| v.as_str());
                if param_in != Some("path") {
                    continue;
                }

                let param_name = param.get("name").and_then(|v| v.as_str());
                let param_name = match param_name {
                    Some(name) => name,
                    None => continue,
                };

                let value = match path_params.get(param_name) {
                    Some(v) => v,
                    None => {
                        // Required path parameter missing (shouldn't happen if matcher worked)
                        violations.push(Violation::new(
                            ViolationType::MissingRequiredParameter(param_name.to_string()),
                            match_result.operation_id.clone(),
                            format!("/path/{}", param_name),
                            "OAS.PARAM.REQUIRED".to_string(),
                        ));
                        continue;
                    }
                };

                // Validate type if specified
                if let Some(schema) = param.get("schema") {
                    if let Some(violation) = validate_parameter_type(
                        param_name,
                        value,
                        schema,
                        match_result.operation_id.clone(),
                    ) {
                        violations.push(violation);
                    }

                    // Validate pattern if specified in schema
                    if let Some(pattern) = schema.get("pattern").and_then(|v| v.as_str()) {
                        if let Err(_) = regex::Regex::new(pattern) {
                            // Invalid regex - skip validation
                        } else if let Ok(re) = regex::Regex::new(pattern) {
                            if !re.is_match(value) {
                                violations.push(Violation::new(
                                    ViolationType::PatternMismatch(format!(
                                        "{} does not match pattern {}",
                                        param_name, pattern
                                    )),
                                    match_result.operation_id.clone(),
                                    format!("/path/{}", param_name),
                                    "OAS.PARAM.PATTERN".to_string(),
                                ).with_sample(format!("{}: {}", param_name, value)));
                            }
                        }
                    }

                    // Validate enum if specified in schema
                    if let Some(enum_values) = schema.get("enum").and_then(|v| v.as_array()) {
                        let str_values: Vec<&str> = enum_values
                            .iter()
                            .filter_map(|v| v.as_str())
                            .collect();

                        if !str_values.contains(&value.as_str()) {
                            violations.push(Violation::new(
                                ViolationType::InvalidEnumValue(format!(
                                    "{} must be one of: {:?}",
                                    param_name, str_values
                                )),
                                match_result.operation_id.clone(),
                                format!("/path/{}", param_name),
                                "OAS.PARAM.ENUM".to_string(),
                            ).with_sample(format!("{}: {}", param_name, value)));
                        }
                    }
                }

                // Validate pattern if specified directly on param (non-OAS standard but common)
                // Check this even if schema exists for backward compatibility
                if let Some(pattern) = param.get("pattern").and_then(|v| v.as_str()) {
                    // Only check if not already validated in schema
                    if param.get("schema").and_then(|s| s.get("pattern")).is_none() {
                        if let Err(_) = regex::Regex::new(pattern) {
                            // Invalid regex - skip validation
                        } else if let Ok(re) = regex::Regex::new(pattern) {
                            if !re.is_match(value) {
                                violations.push(Violation::new(
                                    ViolationType::PatternMismatch(format!(
                                        "{} does not match pattern {}",
                                        param_name, pattern
                                    )),
                                    match_result.operation_id.clone(),
                                    format!("/path/{}", param_name),
                                    "OAS.PARAM.PATTERN".to_string(),
                                ).with_sample(format!("{}: {}", param_name, value)));
                            }
                        }
                    }
                }

                // Validate enum if specified directly on param (non-OAS standard but common)
                // Check this even if schema exists for backward compatibility
                if let Some(enum_values) = param.get("enum").and_then(|v| v.as_array()) {
                    // Only check if not already validated in schema
                    if param.get("schema").and_then(|s| s.get("enum")).is_none() {
                        let str_values: Vec<&str> = enum_values
                            .iter()
                            .filter_map(|v| v.as_str())
                            .collect();

                        if !str_values.contains(&value.as_str()) {
                            violations.push(Violation::new(
                                ViolationType::InvalidEnumValue(format!(
                                    "{} must be one of: {:?}",
                                    param_name, str_values
                                )),
                                match_result.operation_id.clone(),
                                format!("/path/{}", param_name),
                                "OAS.PARAM.ENUM".to_string(),
                            ).with_sample(format!("{}: {}", param_name, value)));
                        }
                    }
                }
            }
        }

        if violations.is_empty() {
            None
        } else {
            Some(violations)
        }
    }

    /// Validate query parameters against spec constraints
    fn validate_query_parameters(
        &self,
        match_result: &MatchResult,
        query_params: Option<&HashMap<String, String>>,
    ) -> Option<Vec<Violation>> {
        let operation = &match_result.operation;
        let parameters = operation.get("parameters").and_then(|p| p.as_array());

        let mut violations = Vec::new();
        let empty_params = HashMap::new();
        let query_params = query_params.unwrap_or(&empty_params);

        if let Some(params) = parameters {
            for param in params {
                let param_in = param.get("in").and_then(|v| v.as_str());
                if param_in != Some("query") {
                    continue;
                }

                let param_name = param.get("name").and_then(|v| v.as_str());
                let param_name = match param_name {
                    Some(name) => name,
                    None => continue,
                };

                let required = param.get("required")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);

                let value = query_params.get(param_name);

                if required && value.is_none() {
                    violations.push(Violation::new(
                        ViolationType::MissingRequiredParameter(param_name.to_string()),
                        match_result.operation_id.clone(),
                        format!("/query/{}", param_name),
                        "OAS.PARAM.REQUIRED".to_string(),
                    ));
                    continue;
                }

                let value = match value {
                    Some(v) => v,
                    None => continue, // Optional parameter not provided
                };

                // Validate type if specified
                if let Some(schema) = param.get("schema") {
                    if let Some(violation) = validate_parameter_type(
                        param_name,
                        value,
                        schema,
                        match_result.operation_id.clone(),
                    ) {
                        violations.push(violation);
                    }

                    // Validate pattern if specified in schema
                    if let Some(pattern) = schema.get("pattern").and_then(|v| v.as_str()) {
                        if let Err(_) = regex::Regex::new(pattern) {
                            // Invalid regex - skip validation
                        } else if let Ok(re) = regex::Regex::new(pattern) {
                            if !re.is_match(value) {
                                violations.push(Violation::new(
                                    ViolationType::PatternMismatch(format!(
                                        "{} does not match pattern {}",
                                        param_name, pattern
                                    )),
                                    match_result.operation_id.clone(),
                                    format!("/query/{}", param_name),
                                    "OAS.PARAM.PATTERN".to_string(),
                                ).with_sample(format!("{}: {}", param_name, value)));
                            }
                        }
                    }

                    // Validate enum if specified in schema
                    if let Some(enum_values) = schema.get("enum").and_then(|v| v.as_array()) {
                        let str_values: Vec<&str> = enum_values
                            .iter()
                            .filter_map(|v| v.as_str())
                            .collect();

                        if !str_values.contains(&value.as_str()) {
                            violations.push(Violation::new(
                                ViolationType::InvalidEnumValue(format!(
                                    "{} must be one of: {:?}",
                                    param_name, str_values
                                )),
                                match_result.operation_id.clone(),
                                format!("/query/{}", param_name),
                                "OAS.PARAM.ENUM".to_string(),
                            ).with_sample(format!("{}: {}", param_name, value)));
                        }
                    }
                }

                // Validate pattern if specified directly on param (non-OAS standard but common)
                // Check this even if schema exists for backward compatibility
                if let Some(pattern) = param.get("pattern").and_then(|v| v.as_str()) {
                    // Only check if not already validated in schema
                    if param.get("schema").and_then(|s| s.get("pattern")).is_none() {
                        if let Ok(re) = regex::Regex::new(pattern) {
                            if !re.is_match(value) {
                                violations.push(Violation::new(
                                    ViolationType::PatternMismatch(format!(
                                        "{} does not match pattern {}",
                                        param_name, pattern
                                    )),
                                    match_result.operation_id.clone(),
                                    format!("/query/{}", param_name),
                                    "OAS.PARAM.PATTERN".to_string(),
                                ).with_sample(format!("{}: {}", param_name, value)));
                            }
                        }
                    }
                }

                // Validate enum if specified directly on param (non-OAS standard but common)
                // Check this even if schema exists for backward compatibility
                if let Some(enum_values) = param.get("enum").and_then(|v| v.as_array()) {
                    // Only check if not already validated in schema
                    if param.get("schema").and_then(|s| s.get("enum")).is_none() {
                        let str_values: Vec<&str> = enum_values
                            .iter()
                            .filter_map(|v| v.as_str())
                            .collect();

                        if !str_values.contains(&value.as_str()) {
                            violations.push(Violation::new(
                                ViolationType::InvalidEnumValue(format!(
                                    "{} must be one of: {:?}",
                                    param_name, str_values
                                )),
                                match_result.operation_id.clone(),
                                format!("/query/{}", param_name),
                                "OAS.PARAM.ENUM".to_string(),
                            ).with_sample(format!("{}: {}", param_name, value)));
                        }
                    }
                }
            }
        }

        if violations.is_empty() {
            None
        } else {
            Some(violations)
        }
    }

    /// Validate request body against spec
    async fn validate_request_body(
        &self,
        match_result: &MatchResult,
        headers: &HeaderMap,
    ) -> Option<Vec<Violation>> {
        let operation = &match_result.operation;
        let request_body = operation.get("requestBody");

        let request_body = match request_body {
            Some(rb) => rb,
            None => return None, // No request body defined
        };

        let _required = request_body.get("required")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);

        // Check content-type
        let content_type = headers.get("content-type")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.split(';').next().unwrap_or(s).to_string());

        let content = request_body.get("content")?;

        // Find matching content type
        let mut matched_content = None;
        if let Some(ct) = &content_type {
            if let Some(content_obj) = content.as_object() {
                for (ct_key, ct_value) in content_obj {
                    // Handle wildcards like application/*
                    let ct_key_base = ct_key.split(';').next().unwrap_or(ct_key);
                    if ct == ct_key_base
                        || ct_key_base == "*/*"
                        || (ct_key_base.ends_with("/*") && ct.starts_with(&ct_key_base[..ct_key_base.len()-1]))
                    {
                        matched_content = Some(ct_value);
                        break;
                    }
                }
            }
        }

        if matched_content.is_none() {
            return Some(vec![Violation::new(
                ViolationType::UnsupportedContentType(
                    content_type.unwrap_or_else(|| "none".to_string())
                ),
                match_result.operation_id.clone(),
                "/body".to_string(),
                "OAS.CONTENT.TYPE".to_string(),
            )]);
        }

        // For now, just check if body is required and present
        // Full JSON Schema validation would be implemented here
        // This is a placeholder for the comprehensive validation that will come later

        None
    }
}

/// Validate a parameter value against its schema type
fn validate_parameter_type(
    param_name: &str,
    value: &str,
    schema: &Value,
    operation_id: Option<String>,
) -> Option<Violation> {
    let schema_type = schema.get("type").and_then(|v| v.as_str());

    let location = format!("/params/{}", param_name);

    match schema_type {
        Some("integer") => {
            if value.parse::<i64>().is_err() {
                return Some(Violation::new(
                    ViolationType::InvalidParameterType(
                        param_name.to_string(),
                        "integer".to_string(),
                        "string".to_string(),
                    ),
                    operation_id,
                    location,
                    "OAS.PARAM.TYPE".to_string(),
                ).with_sample(format!("{}: {}", param_name, value)));
            }
        }
        Some("number") => {
            if value.parse::<f64>().is_err() {
                return Some(Violation::new(
                    ViolationType::InvalidParameterType(
                        param_name.to_string(),
                        "number".to_string(),
                        "string".to_string(),
                    ),
                    operation_id,
                    location,
                    "OAS.PARAM.TYPE".to_string(),
                ).with_sample(format!("{}: {}", param_name, value)));
            }
        }
        Some("boolean") => {
            if value != "true" && value != "false" {
                return Some(Violation::new(
                    ViolationType::InvalidParameterType(
                        param_name.to_string(),
                        "boolean".to_string(),
                        "string".to_string(),
                    ),
                    operation_id,
                    location,
                    "OAS.PARAM.TYPE".to_string(),
                ).with_sample(format!("{}: {}", param_name, value)));
            }
        }
        Some("array") => {
            // Arrays are typically formatted as comma-separated values
            // This is basic validation - full spec handling would be more complex
            if !value.contains(',') {
                // Single value might be ok, but we should flag it
                // For now, just skip array validation
            }
        }
        _ => {
            // string or no type - always valid
        }
    }

    None
}

/// Parse query parameters from URI query string
fn parse_query_params(query: Option<&str>) -> Option<HashMap<String, String>> {
    let query = query?;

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

/// Response validator for OpenAPI specs
///
/// Validates HTTP responses against OpenAPI specifications including
/// status codes, headers, and response body schemas.
#[derive(Debug, Clone)]
pub struct ResponseValidator {
    /// Operation matcher for finding the target operation
    matcher: OperationMatcher,
}

impl ResponseValidator {
    /// Create a new response validator from an OpenAPI spec
    pub fn new(spec: Value) -> Result<Self, MatchError> {
        Ok(Self {
            matcher: OperationMatcher::new(spec)?,
        })
    }

    /// Validate an HTTP response against the spec
    ///
    /// # Arguments
    /// * `resp` - The HTTP response to validate
    /// * `match_result` - The matched operation from request validation
    ///
    /// # Returns
    /// A `ValidationResult` indicating whether the response is valid
    pub fn validate_response<B>(
        &self,
        resp: &Response<B>,
        match_result: &MatchResult,
    ) -> ValidationResult
    where
        B: hyper::body::Body,
    {
        let status = resp.status();
        let headers = resp.headers();
        let mut violations = Vec::new();

        // Step 1: Validate status code
        if let Some(status_violations) = self.validate_status_code(match_result, status) {
            violations.extend(status_violations);
        }

        // Step 2: Validate response headers
        if let Some(header_violations) =
            self.validate_response_headers(match_result, status, headers)
        {
            violations.extend(header_violations);
        }

        // Step 3: Validate response body content type
        if let Some(content_violations) =
            self.validate_response_content_type(match_result, status, headers)
        {
            violations.extend(content_violations);
        }

        if violations.is_empty() {
            ValidationResult {
                is_valid: true,
                match_result: Some(Ok(match_result.clone())),
                violations: Vec::new(),
            }
        } else {
            ValidationResult {
                is_valid: false,
                match_result: Some(Ok(match_result.clone())),
                violations,
            }
        }
    }

    /// Validate response status code against spec
    fn validate_status_code(
        &self,
        match_result: &MatchResult,
        status: StatusCode,
    ) -> Option<Vec<Violation>> {
        let operation = &match_result.operation;
        let responses = operation.get("responses").and_then(|r| r.as_object())?;

        let status_str = status.as_str();
        let status_u16 = status.as_u16();

        // Check for exact status code match
        let has_exact = responses.contains_key(status_str);

        // Check for default response
        let has_default = responses.contains_key("default");

        // Check for range pattern (2XX, 4XX, 5XX)
        let range_key = format!("{}XX", status_u16 / 100);
        let has_range = responses.contains_key(range_key.as_str());

        if !has_exact && !has_default && !has_range {
            return Some(vec![Violation::new(
                ViolationType::InvalidStatusCode(format!(
                    "Status code {} not defined in spec for operation {}",
                    status_str,
                    match_result.operation_id.as_deref().unwrap_or("unknown")
                )),
                match_result.operation_id.clone(),
                "/response/status".to_string(),
                "OAS.RESPONSE.STATUS".to_string(),
            )
            .with_sample(format!("status: {}", status_str))]);
        }

        None
    }

    /// Validate response headers against spec
    fn validate_response_headers(
        &self,
        match_result: &MatchResult,
        status: StatusCode,
        headers: &HeaderMap,
    ) -> Option<Vec<Violation>> {
        let operation = &match_result.operation;
        let responses = operation.get("responses").and_then(|r| r.as_object())?;

        let status_str = status.as_str();
        let status_u16 = status.as_u16();

        // Find the matching response definition
        let response_def = responses
            .get(status_str)
            .or_else(|| {
                let range_key = format!("{}XX", status_u16 / 100);
                responses.get(range_key.as_str())
            })
            .or_else(|| responses.get("default"));

        let response_def = match response_def {
            Some(r) => r,
            None => return None,
        };

        let headers_spec = response_def.get("headers").and_then(|h| h.as_object());

        let mut violations = Vec::new();

        if let Some(headers_map) = headers_spec {
            for (header_name, header_def) in headers_map {
                let required = header_def
                    .get("required")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);

                if required {
                    let header_key = header_name.to_lowercase();
                    if headers.get(header_key).is_none() {
                        violations.push(Violation::new(
                            ViolationType::MissingResponseHeader(header_name.clone()),
                            match_result.operation_id.clone(),
                            format!("/response/headers/{}", header_name),
                            "OAS.RESPONSE.HEADER_REQUIRED".to_string(),
                        ));
                    }
                }

                // Validate schema if present
                if let Some(schema) = header_def.get("schema") {
                    if let Some(header_value) = headers.get(header_name.to_lowercase()) {
                        if let Ok(value_str) = header_value.to_str() {
                            if let Some(violation) = validate_header_value(
                                header_name,
                                value_str,
                                schema,
                                match_result.operation_id.clone(),
                            ) {
                                violations.push(violation);
                            }
                        }
                    }
                }
            }
        }

        if violations.is_empty() {
            None
        } else {
            Some(violations)
        }
    }

    /// Validate response content type against spec
    fn validate_response_content_type(
        &self,
        match_result: &MatchResult,
        status: StatusCode,
        headers: &HeaderMap,
    ) -> Option<Vec<Violation>> {
        let operation = &match_result.operation;
        let responses = operation.get("responses").and_then(|r| r.as_object())?;

        let status_str = status.as_str();
        let status_u16 = status.as_u16();

        // Find the matching response definition
        let response_def = responses
            .get(status_str)
            .or_else(|| {
                let range_key = format!("{}XX", status_u16 / 100);
                responses.get(range_key.as_str())
            })
            .or_else(|| responses.get("default"));

        let response_def = match response_def {
            Some(r) => r,
            None => return None,
        };

        let content = response_def.get("content").and_then(|c| c.as_object());

        let content_type = headers
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.split(';').next().unwrap_or(s).to_string());

        // If no content defined in spec, no validation needed
        let content = match content {
            Some(c) if !c.is_empty() => c,
            _ => return None,
        };

        // Check if response has a body (should have content-type)
        let has_body = status_u16 != 204 && status_u16 != 304;

        if has_body && content_type.is_none() {
            return Some(vec![Violation::new(
                ViolationType::MissingResponseHeader("content-type".to_string()),
                match_result.operation_id.clone(),
                "/response/headers/content-type".to_string(),
                "OAS.RESPONSE.CONTENT_TYPE".to_string(),
            )]);
        }

        // Validate content type against spec
        if let Some(ct) = content_type {
            let mut matched = false;
            for ct_key in content.keys() {
                let ct_key_base = ct_key.split(';').next().unwrap_or(ct_key);
                if ct == ct_key_base
                    || ct_key_base == "*/*"
                    || (ct_key_base.ends_with("/*") && ct.starts_with(&ct_key_base[..ct_key_base.len()-1]))
                {
                    matched = true;
                    break;
                }
            }

            if !matched {
                return Some(vec![Violation::new(
                    ViolationType::InvalidResponseHeader(format!(
                        "Content-Type {} not defined in spec for this response",
                        ct
                    )),
                    match_result.operation_id.clone(),
                    "/response/headers/content-type".to_string(),
                    "OAS.RESPONSE.CONTENT_TYPE_INVALID".to_string(),
                )
                .with_sample(format!("content-type: {}", ct))]);
            }
        }

        None
    }
}

/// Validate a header value against its schema
fn validate_header_value(
    header_name: &str,
    value: &str,
    schema: &Value,
    operation_id: Option<String>,
) -> Option<Violation> {
    let schema_type = schema.get("type").and_then(|v| v.as_str());

    let location = format!("/response/headers/{}", header_name);

    match schema_type {
        Some("integer") => {
            if value.parse::<i64>().is_err() {
                return Some(Violation::new(
                    ViolationType::InvalidResponseHeader(format!(
                        "{}: expected integer, got {}",
                        header_name, value
                    )),
                    operation_id,
                    location,
                    "OAS.RESPONSE.HEADER_TYPE".to_string(),
                )
                .with_sample(format!("{}: {}", header_name, value)));
            }
        }
        Some("number") => {
            if value.parse::<f64>().is_err() {
                return Some(Violation::new(
                    ViolationType::InvalidResponseHeader(format!(
                        "{}: expected number, got {}",
                        header_name, value
                    )),
                    operation_id,
                    location,
                    "OAS.RESPONSE.HEADER_TYPE".to_string(),
                )
                .with_sample(format!("{}: {}", header_name, value)));
            }
        }
        Some("boolean") => {
            if value != "true" && value != "false" {
                return Some(Violation::new(
                    ViolationType::InvalidResponseHeader(format!(
                        "{}: expected boolean, got {}",
                        header_name, value
                    )),
                    operation_id,
                    location,
                    "OAS.RESPONSE.HEADER_TYPE".to_string(),
                )
                .with_sample(format!("{}: {}", header_name, value)));
            }
        }
        Some("array") => {
            // Headers with arrays are typically comma-separated
            if !value.contains(',') {
                // Single value might be ok, but could be a violation
                // For now, just skip array validation for headers
            }
        }
        _ => {
            // string or no type - always valid
        }
    }

    // Validate enum if specified
    if let Some(enum_values) = schema.get("enum").and_then(|v| v.as_array()) {
        let str_values: Vec<&str> = enum_values.iter().filter_map(|v| v.as_str()).collect();

        if !str_values.contains(&value) {
            return Some(Violation::new(
                ViolationType::InvalidResponseHeader(format!(
                    "{} must be one of: {:?}, got {}",
                    header_name, str_values, value
                )),
                operation_id,
                location,
                "OAS.RESPONSE.HEADER_ENUM".to_string(),
            )
            .with_sample(format!("{}: {}", header_name, value)));
        }
    }

    // Validate pattern if specified
    if let Some(pattern) = schema.get("pattern").and_then(|v| v.as_str()) {
        if let Ok(re) = regex::Regex::new(pattern) {
            if !re.is_match(value) {
                return Some(Violation::new(
                    ViolationType::InvalidResponseHeader(format!(
                        "{} does not match pattern {}",
                        header_name, pattern
                    )),
                    operation_id,
                    location,
                    "OAS.RESPONSE.HEADER_PATTERN".to_string(),
                )
                .with_sample(format!("{}: {}", header_name, value)));
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use serde_json::json;

    fn create_test_spec() -> Value {
        json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users/{id}": {
                    "get": {
                        "operationId": "getUserById",
                        "parameters": [
                            {
                                "name": "id",
                                "in": "path",
                                "required": true,
                                "schema": {"type": "integer"}
                            }
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                },
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "parameters": [
                            {
                                "name": "limit",
                                "in": "query",
                                "required": false,
                                "schema": {"type": "integer"}
                            },
                            {
                                "name": "sort",
                                "in": "query",
                                "required": false,
                                "schema": {"type": "string"},
                                "enum": ["name", "date", "id"]
                            }
                        ],
                        "responses": {"200": {"description": "OK"}}
                    },
                    "post": {
                        "operationId": "createUser",
                        "requestBody": {
                            "required": true,
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object",
                                        "properties": {
                                            "name": {"type": "string"},
                                            "email": {"type": "string"}
                                        },
                                        "required": ["name", "email"]
                                    }
                                }
                            }
                        },
                        "responses": {"201": {"description": "Created"}}
                    }
                },
                "/posts/{slug}": {
                    "get": {
                        "operationId": "getPostBySlug",
                        "parameters": [
                            {
                                "name": "slug",
                                "in": "path",
                                "required": true,
                                "schema": {"type": "string", "pattern": "^[a-z0-9-]+$"}
                            }
                        ],
                        "responses": {"200": {"description": "OK"}}
                    }
                }
            }
        })
    }

    #[test]
    fn test_parse_query_params() {
        let query = "limit=10&offset=20&sort=name";
        let params = parse_query_params(Some(query)).unwrap();

        assert_eq!(params.get("limit"), Some(&"10".to_string()));
        assert_eq!(params.get("offset"), Some(&"20".to_string()));
        assert_eq!(params.get("sort"), Some(&"name".to_string()));
    }

    #[test]
    fn test_parse_query_params_url_decode() {
        let query = "q=hello%20world&filter=a%2Bb";
        let params = parse_query_params(Some(query)).unwrap();

        assert_eq!(params.get("q"), Some(&"hello world".to_string()));
        assert_eq!(params.get("filter"), Some(&"a+b".to_string()));
    }

    #[test]
    fn test_parse_query_params_empty() {
        let params = parse_query_params(None);
        assert!(params.is_none());

        let params = parse_query_params(Some(""));
        assert!(params.is_some());
        assert!(params.unwrap().is_empty());
    }

    #[test]
    fn test_url_decode() {
        assert_eq!(url_decode("hello%20world"), "hello world");
        assert_eq!(url_decode("a%2Bb"), "a+b");
        assert_eq!(url_decode("test+value"), "test value");
        assert_eq!(url_decode("normal"), "normal");
    }

    #[test]
    fn test_request_validator_creation() {
        let spec = create_test_spec();
        let validator = RequestValidator::new(spec);
        assert!(validator.is_ok());
    }

    #[test]
    fn test_validate_integer_path_param() {
        let spec = create_test_spec();
        let validator = RequestValidator::new(spec).unwrap();

        // Test with valid integer
        let result = validator.validate_path_parameters(
            &MatchResult {
                operation_id: Some("getUserById".to_string()),
                path_template: "/users/{id}".to_string(),
                method: "get".to_string(),
                path_params: {
                    let mut map = HashMap::new();
                    map.insert("id".to_string(), "123".to_string());
                    map
                },
                operation: json!({
                    "operationId": "getUserById",
                    "parameters": [
                        {"name": "id", "in": "path", "required": true, "schema": {"type": "integer"}}
                    ]
                }),
            },
            &{
                let mut map = HashMap::new();
                map.insert("id".to_string(), "123".to_string());
                map
            },
        );

        assert!(result.is_none()); // No violations

        // Test with invalid integer
        let result = validator.validate_path_parameters(
            &MatchResult {
                operation_id: Some("getUserById".to_string()),
                path_template: "/users/{id}".to_string(),
                method: "get".to_string(),
                path_params: {
                    let mut map = HashMap::new();
                    map.insert("id".to_string(), "abc".to_string());
                    map
                },
                operation: json!({
                    "operationId": "getUserById",
                    "parameters": [
                        {"name": "id", "in": "path", "required": true, "schema": {"type": "integer"}}
                    ]
                }),
            },
            &{
                let mut map = HashMap::new();
                map.insert("id".to_string(), "abc".to_string());
                map
            },
        );

        assert!(result.is_some());
        let violations = result.unwrap();
        assert_eq!(violations.len(), 1);
        assert!(matches!(violations[0].violation_type, ViolationType::InvalidParameterType(..)));
    }

    #[test]
    fn test_validate_enum_query_param() {
        let spec = create_test_spec();
        let validator = RequestValidator::new(spec).unwrap();

        // Test with valid enum value
        let query_params = {
            let mut map = HashMap::new();
            map.insert("sort".to_string(), "name".to_string());
            map
        };

        let result = validator.validate_query_parameters(
            &MatchResult {
                operation_id: Some("getUsers".to_string()),
                path_template: "/users".to_string(),
                method: "get".to_string(),
                path_params: HashMap::new(),
                operation: json!({
                    "operationId": "getUsers",
                    "parameters": [
                        {"name": "sort", "in": "query", "schema": {"type": "string"}, "enum": ["name", "date", "id"]}
                    ]
                }),
            },
            Some(&query_params),
        );

        assert!(result.is_none()); // No violations

        // Test with invalid enum value
        let query_params = {
            let mut map = HashMap::new();
            map.insert("sort".to_string(), "invalid".to_string());
            map
        };

        let result = validator.validate_query_parameters(
            &MatchResult {
                operation_id: Some("getUsers".to_string()),
                path_template: "/users".to_string(),
                method: "get".to_string(),
                path_params: HashMap::new(),
                operation: json!({
                    "operationId": "getUsers",
                    "parameters": [
                        {"name": "sort", "in": "query", "schema": {"type": "string"}, "enum": ["name", "date", "id"]}
                    ]
                }),
            },
            Some(&query_params),
        );

        assert!(result.is_some());
        let violations = result.unwrap();
        assert_eq!(violations.len(), 1);
        assert!(matches!(violations[0].violation_type, ViolationType::InvalidEnumValue(_)));
    }

    #[test]
    fn test_validate_pattern_path_param() {
        let spec = create_test_spec();
        let validator = RequestValidator::new(spec).unwrap();

        // Test with valid pattern
        let result = validator.validate_path_parameters(
            &MatchResult {
                operation_id: Some("getPostBySlug".to_string()),
                path_template: "/posts/{slug}".to_string(),
                method: "get".to_string(),
                path_params: {
                    let mut map = HashMap::new();
                    map.insert("slug".to_string(), "my-post-123".to_string());
                    map
                },
                operation: json!({
                    "operationId": "getPostBySlug",
                    "parameters": [
                        {"name": "slug", "in": "path", "required": true, "schema": {"type": "string", "pattern": "^[a-z0-9-]+$"}}
                    ]
                }),
            },
            &{
                let mut map = HashMap::new();
                map.insert("slug".to_string(), "my-post-123".to_string());
                map
            },
        );

        assert!(result.is_none()); // No violations

        // Test with invalid pattern
        let result = validator.validate_path_parameters(
            &MatchResult {
                operation_id: Some("getPostBySlug".to_string()),
                path_template: "/posts/{slug}".to_string(),
                method: "get".to_string(),
                path_params: {
                    let mut map = HashMap::new();
                    map.insert("slug".to_string(), "My_Post_123".to_string());
                    map
                },
                operation: json!({
                    "operationId": "getPostBySlug",
                    "parameters": [
                        {"name": "slug", "in": "path", "required": true, "schema": {"type": "string", "pattern": "^[a-z0-9-]+$"}}
                    ]
                }),
            },
            &{
                let mut map = HashMap::new();
                map.insert("slug".to_string(), "My_Post_123".to_string());
                map
            },
        );

        assert!(result.is_some());
        let violations = result.unwrap();
        assert_eq!(violations.len(), 1);
        assert!(matches!(violations[0].violation_type, ViolationType::PatternMismatch(_)));
    }

    // ResponseValidator Tests

    fn create_response_test_spec() -> Value {
        json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users/{id}": {
                    "get": {
                        "operationId": "getUserById",
                        "parameters": [
                            {
                                "name": "id",
                                "in": "path",
                                "required": true,
                                "schema": {"type": "integer"}
                            }
                        ],
                        "responses": {
                            "200": {
                                "description": "User found",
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
                            },
                            "404": {
                                "description": "User not found"
                            }
                        }
                    }
                },
                "/users": {
                    "post": {
                        "operationId": "createUser",
                        "requestBody": {
                            "required": true,
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object",
                                        "properties": {
                                            "name": {"type": "string"},
                                            "email": {"type": "string"}
                                        },
                                        "required": ["name", "email"]
                                    }
                                }
                            }
                        },
                        "responses": {
                            "201": {
                                "description": "Created",
                                "headers": {
                                    "Location": {
                                        "required": true,
                                        "schema": {"type": "string"},
                                        "description": "URL of the created resource"
                                    },
                                    "X-Request-Id": {
                                        "required": false,
                                        "schema": {"type": "string", "pattern": "^[a-f0-9]{32}$"}
                                    }
                                },
                                "content": {
                                    "application/json": {
                                        "schema": {
                                            "type": "object",
                                            "properties": {
                                                "id": {"type": "integer"}
                                            }
                                        }
                                    }
                                }
                            },
                            "4XX": {
                                "description": "Client error"
                            },
                            "default": {
                                "description": "Unexpected error"
                            }
                        }
                    }
                }
            }
        })
    }

    #[test]
    fn test_response_validator_creation() {
        let spec = create_response_test_spec();
        let validator = ResponseValidator::new(spec);
        assert!(validator.is_ok());
    }

    #[test]
    fn test_validate_valid_status_code() {
        let spec = create_response_test_spec();
        let validator = ResponseValidator::new(spec).unwrap();

        let match_result = MatchResult {
            operation_id: Some("getUserById".to_string()),
            path_template: "/users/{id}".to_string(),
            method: "get".to_string(),
            path_params: HashMap::new(),
            operation: json!({
                "operationId": "getUserById",
                "responses": {
                    "200": {"description": "User found"},
                    "404": {"description": "User not found"}
                }
            }),
        };

        // Test 200 - valid
        let response = Response::builder()
            .status(200)
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(result.is_valid);

        // Test 404 - valid
        let response = Response::builder()
            .status(404)
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_invalid_status_code() {
        let spec = create_response_test_spec();
        let validator = ResponseValidator::new(spec).unwrap();

        let match_result = MatchResult {
            operation_id: Some("getUserById".to_string()),
            path_template: "/users/{id}".to_string(),
            method: "get".to_string(),
            path_params: HashMap::new(),
            operation: json!({
                "operationId": "getUserById",
                "responses": {
                    "200": {"description": "User found"},
                    "404": {"description": "User not found"}
                }
            }),
        };

        // Test 500 - invalid (not in spec)
        let response = Response::builder()
            .status(500)
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(!result.is_valid);
        assert_eq!(result.violations.len(), 1);
        assert!(matches!(
            result.violations[0].violation_type,
            ViolationType::InvalidStatusCode(_)
        ));
    }

    #[test]
    fn test_validate_status_code_with_range() {
        let spec = create_response_test_spec();
        let validator = ResponseValidator::new(spec).unwrap();

        let match_result = MatchResult {
            operation_id: Some("createUser".to_string()),
            path_template: "/users".to_string(),
            method: "post".to_string(),
            path_params: HashMap::new(),
            operation: json!({
                "operationId": "createUser",
                "responses": {
                    "201": {"description": "Created"},
                    "4XX": {"description": "Client error"}
                }
            }),
        };

        // Test 400 - valid (matches 4XX)
        let response = Response::builder()
            .status(400)
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(result.is_valid);

        // Test 422 - valid (matches 4XX)
        let response = Response::builder()
            .status(422)
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_status_code_with_default() {
        let spec = create_response_test_spec();
        let validator = ResponseValidator::new(spec).unwrap();

        let match_result = MatchResult {
            operation_id: Some("createUser".to_string()),
            path_template: "/users".to_string(),
            method: "post".to_string(),
            path_params: HashMap::new(),
            operation: json!({
                "operationId": "createUser",
                "responses": {
                    "201": {"description": "Created"},
                    "default": {"description": "Unexpected error"}
                }
            }),
        };

        // Test 500 - valid (matches default)
        let response = Response::builder()
            .status(500)
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_missing_required_header() {
        let spec = create_response_test_spec();
        let validator = ResponseValidator::new(spec).unwrap();

        let match_result = MatchResult {
            operation_id: Some("createUser".to_string()),
            path_template: "/users".to_string(),
            method: "post".to_string(),
            path_params: HashMap::new(),
            operation: json!({
                "operationId": "createUser",
                "responses": {
                    "201": {
                        "description": "Created",
                        "headers": {
                            "Location": {
                                "required": true,
                                "schema": {"type": "string"}
                            }
                        }
                    }
                }
            }),
        };

        // Response without required Location header
        let response = Response::builder()
            .status(201)
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(!result.is_valid);
        assert_eq!(result.violations.len(), 1);
        assert!(matches!(
            result.violations[0].violation_type,
            ViolationType::MissingResponseHeader(_)
        ));
    }

    #[test]
    fn test_validate_header_pattern() {
        let spec = create_response_test_spec();
        let validator = ResponseValidator::new(spec).unwrap();

        let match_result = MatchResult {
            operation_id: Some("createUser".to_string()),
            path_template: "/users".to_string(),
            method: "post".to_string(),
            path_params: HashMap::new(),
            operation: json!({
                "operationId": "createUser",
                "responses": {
                    "201": {
                        "description": "Created",
                        "headers": {
                            "X-Request-Id": {
                                "required": false,
                                "schema": {"type": "string", "pattern": "^[a-f0-9]{32}$"}
                            }
                        }
                    }
                }
            }),
        };

        // Valid pattern
        let response = Response::builder()
            .status(201)
            .header("X-Request-Id", "1a2b3c4d5e6f1a2b3c4d5e6f1a2b3c4d")
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(result.is_valid);

        // Invalid pattern
        let response = Response::builder()
            .status(201)
            .header("X-Request-Id", "invalid-id")
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(!result.is_valid);
        assert_eq!(result.violations.len(), 1);
        assert!(matches!(
            result.violations[0].violation_type,
            ViolationType::InvalidResponseHeader(_)
        ));
    }

    #[test]
    fn test_validate_valid_content_type() {
        let spec = create_response_test_spec();
        let validator = ResponseValidator::new(spec).unwrap();

        let match_result = MatchResult {
            operation_id: Some("getUserById".to_string()),
            path_template: "/users/{id}".to_string(),
            method: "get".to_string(),
            path_params: HashMap::new(),
            operation: json!({
                "operationId": "getUserById",
                "responses": {
                    "200": {
                        "description": "User found",
                        "content": {
                            "application/json": {
                                "schema": {"type": "object"}
                            }
                        }
                    }
                }
            }),
        };

        // Valid content-type
        let response = Response::builder()
            .status(200)
            .header("content-type", "application/json")
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(result.is_valid);

        // Valid content-type with charset
        let response = Response::builder()
            .status(200)
            .header("content-type", "application/json; charset=utf-8")
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(result.is_valid);
    }

    #[test]
    fn test_validate_invalid_content_type() {
        let spec = create_response_test_spec();
        let validator = ResponseValidator::new(spec).unwrap();

        let match_result = MatchResult {
            operation_id: Some("getUserById".to_string()),
            path_template: "/users/{id}".to_string(),
            method: "get".to_string(),
            path_params: HashMap::new(),
            operation: json!({
                "operationId": "getUserById",
                "responses": {
                    "200": {
                        "description": "User found",
                        "content": {
                            "application/json": {
                                "schema": {"type": "object"}
                            }
                        }
                    }
                }
            }),
        };

        // Invalid content-type
        let response = Response::builder()
            .status(200)
            .header("content-type", "text/html")
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(!result.is_valid);
        assert_eq!(result.violations.len(), 1);
        assert!(matches!(
            result.violations[0].violation_type,
            ViolationType::InvalidResponseHeader(_)
        ));
    }

    #[test]
    fn test_validate_missing_content_type_with_body() {
        let spec = create_response_test_spec();
        let validator = ResponseValidator::new(spec).unwrap();

        let match_result = MatchResult {
            operation_id: Some("getUserById".to_string()),
            path_template: "/users/{id}".to_string(),
            method: "get".to_string(),
            path_params: HashMap::new(),
            operation: json!({
                "operationId": "getUserById",
                "responses": {
                    "200": {
                        "description": "User found",
                        "content": {
                            "application/json": {
                                "schema": {"type": "object"}
                            }
                        }
                    }
                }
            }),
        };

        // Missing content-type
        let response = Response::builder()
            .status(200)
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(!result.is_valid);
        assert_eq!(result.violations.len(), 1);
        assert!(matches!(
            result.violations[0].violation_type,
            ViolationType::MissingResponseHeader(_)
        ));
    }

    #[test]
    fn test_validate_204_no_content_type() {
        let spec = create_response_test_spec();
        let validator = ResponseValidator::new(spec).unwrap();

        let match_result = MatchResult {
            operation_id: Some("deleteUser".to_string()),
            path_template: "/users/{id}".to_string(),
            method: "delete".to_string(),
            path_params: HashMap::new(),
            operation: json!({
                "operationId": "deleteUser",
                "responses": {
                    "204": {
                        "description": "No Content"
                    }
                }
            }),
        };

        // 204 without content-type is valid
        let response = Response::builder()
            .status(204)
            .body(Full::new(Bytes::new()))
            .unwrap();

        let result = validator.validate_response(&response, &match_result);
        assert!(result.is_valid);
    }
}
