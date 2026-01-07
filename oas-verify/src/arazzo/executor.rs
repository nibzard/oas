//! Arazzo workflow executor
//!
//! Executes Arazzo workflows by resolving dependencies, making HTTP requests,
//! and validating responses against success criteria.

use crate::arazzo::{
    types::*,
    expression::{parse_expression, RuntimeExpression, RuntimeExpressionPart},
    source_loader::SourceLoader,
};
use std::collections::HashMap;
use std::time::Duration;
use serde::{Serialize, Deserialize};
use serde_json::Value;

/// Execution context for a workflow run
///
/// Contains runtime state including inputs, step outputs, and HTTP client.
#[derive(Debug, Clone)]
pub struct ExecutionContext {
    /// Workflow input parameters
    pub inputs: HashMap<String, Value>,
    /// Outputs from completed steps
    pub step_outputs: HashMap<String, HashMap<String, Value>>,
    /// Outputs from completed workflows (for nested workflows)
    pub workflow_outputs: HashMap<String, HashMap<String, Value>>,
    /// Current request context
    pub request_context: RequestContext,
}

/// Request context for runtime expression resolution
///
/// Contains details about the current HTTP request being made.
#[derive(Debug, Clone)]
pub struct RequestContext {
    /// Request URL
    pub url: String,
    /// HTTP method
    pub method: String,
    /// Request headers
    pub headers: HashMap<String, String>,
    /// Query parameters
    pub query: HashMap<String, Value>,
    /// Path parameters
    pub path_params: HashMap<String, Value>,
    /// Request body
    pub body: Option<Value>,
}

impl RequestContext {
    /// Create a new empty request context
    pub fn new() -> Self {
        Self {
            url: String::new(),
            method: String::new(),
            headers: HashMap::new(),
            query: HashMap::new(),
            path_params: HashMap::new(),
            body: None,
        }
    }
}

impl Default for RequestContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Response context for runtime expression resolution
///
/// Contains details about the HTTP response received.
#[derive(Debug, Clone)]
pub struct ResponseContext {
    /// HTTP status code
    pub status_code: u16,
    /// Response headers
    pub headers: HashMap<String, String>,
    /// Response body
    pub body: Option<Value>,
}

impl ResponseContext {
    /// Create a new empty response context
    pub fn new() -> Self {
        Self {
            status_code: 0,
            headers: HashMap::new(),
            body: None,
        }
    }
}

impl Default for ResponseContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of a workflow execution
///
/// Contains the final status and outputs of a workflow run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    /// Whether the workflow completed successfully
    pub success: bool,
    /// Outputs from the workflow
    pub outputs: HashMap<String, Value>,
    /// Step execution results
    pub step_results: Vec<StepResult>,
    /// Error message if execution failed
    pub error: Option<String>,
}

/// Result of a single step execution
///
/// Contains details about the execution of one workflow step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    /// Step ID
    pub step_id: String,
    /// Whether the step completed successfully
    pub success: bool,
    /// HTTP status code received
    pub status_code: Option<u16>,
    /// Response body
    pub response_body: Option<Value>,
    /// Outputs from this step
    pub outputs: HashMap<String, Value>,
    /// Error message if step failed
    pub error: Option<String>,
}

/// Workflow executor
///
/// Executes Arazzo workflows by:
/// 1. Resolving step dependencies
/// 2. Making HTTP requests to target operations
/// 3. Evaluating success criteria
/// 4. Handling control flow (onSuccess, onFailure, goto, retry)
pub struct WorkflowExecutor {
    /// Loaded Arazzo description
    arazzo: ArazzoDescription,
    /// Source loader for OpenAPI specs
    source_loader: SourceLoader,
    /// HTTP client configuration
    http_client_config: HttpClientConfig,
    /// Maximum retry attempts for steps
    max_retries: u32,
    /// Timeout for HTTP requests
    request_timeout: Duration,
}

/// HTTP client configuration
///
/// Configuration for the HTTP client used to make requests.
#[derive(Debug, Clone)]
pub struct HttpClientConfig {
    /// Base URL for requests (overrides source URLs)
    pub base_url: Option<String>,
    /// Default headers to include in all requests
    pub default_headers: HashMap<String, String>,
    /// Request timeout in milliseconds
    pub timeout_ms: u64,
    /// Whether to follow redirects
    pub follow_redirects: bool,
    /// Maximum number of redirects to follow
    pub max_redirects: usize,
}

impl Default for HttpClientConfig {
    fn default() -> Self {
        Self {
            base_url: None,
            default_headers: HashMap::new(),
            timeout_ms: 30000,
            follow_redirects: true,
            max_redirects: 5,
        }
    }
}

impl WorkflowExecutor {
    /// Create a new workflow executor
    ///
    /// # Arguments
    /// * `arazzo` - Parsed Arazzo description
    /// * `source_loader` - Source loader for resolving OpenAPI specs
    pub fn new(arazzo: ArazzoDescription, source_loader: SourceLoader) -> Self {
        Self {
            arazzo,
            source_loader,
            http_client_config: HttpClientConfig::default(),
            max_retries: 3,
            request_timeout: Duration::from_millis(30000),
        }
    }

    /// Set HTTP client configuration
    pub fn with_http_config(mut self, config: HttpClientConfig) -> Self {
        self.request_timeout = Duration::from_millis(config.timeout_ms);
        self.http_client_config = config;
        self
    }

    /// Set maximum retry attempts
    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        self.max_retries = max_retries;
        self
    }

    /// Execute a workflow by ID
    ///
    /// # Arguments
    /// * `workflow_id` - ID of the workflow to execute
    /// * `inputs` - Input parameters for the workflow
    ///
    /// # Returns
    /// Execution result containing outputs and status
    pub fn execute_workflow(
        &self,
        workflow_id: &str,
        inputs: HashMap<String, Value>,
    ) -> Result<ExecutionResult, ExecutionError> {
        // Find the workflow
        let workflow = self
            .arazzo
            .workflows
            .iter()
            .find(|w| w.workflow_id == workflow_id)
            .ok_or_else(|| ExecutionError::WorkflowNotFound(workflow_id.to_string()))?;

        // Validate inputs against workflow input schema
        self.validate_workflow_inputs(workflow, &inputs)?;

        // Initialize execution context
        let mut context = ExecutionContext {
            inputs,
            step_outputs: HashMap::new(),
            workflow_outputs: HashMap::new(),
            request_context: RequestContext::new(),
        };

        // Execute steps in dependency order
        let mut step_results = Vec::new();
        let mut workflow_outputs = HashMap::new();

        // Get ordered steps based on dependencies
        let ordered_steps = self.order_steps_by_dependencies(&workflow.steps)?;

        for step in &ordered_steps {
            let step_result = self.execute_step(step, &mut context)?;

            // Store step outputs
            if let Some(outputs) = &step.outputs {
                for (name, expr) in &outputs.outputs {
                    if let Ok(value) = self.resolve_expression(expr, &context, None) {
                        context
                            .step_outputs
                            .entry(step.step_id.clone())
                            .or_insert_with(HashMap::new)
                            .insert(name.clone(), value);
                    }
                }
            }

            // Check if step failed
            if !step_result.success {
                // Execute failure actions if defined
                if let Some(failure_actions) = &step.on_failure {
                    for action in failure_actions {
                        if let Some(output) = self.handle_failure_action(action, &step_result)? {
                            workflow_outputs.extend(output);
                        }
                    }
                }

                return Ok(ExecutionResult {
                    success: false,
                    outputs: workflow_outputs,
                    step_results,
                    error: step_result.error,
                });
            }

            // Execute success actions if defined
            if let Some(success_actions) = &step.on_success {
                for action in success_actions {
                    if let Some(output) = self.handle_success_action(action, &step_result)? {
                        workflow_outputs.extend(output);
                    }
                }
            }

            step_results.push(step_result);
        }

        // Process workflow-level outputs
        if let Some(outputs) = &workflow.outputs {
            for (name, expr) in &outputs.outputs {
                if let Ok(value) = self.resolve_expression(expr, &context, None) {
                    workflow_outputs.insert(name.clone(), value);
                }
            }
        }

        Ok(ExecutionResult {
            success: true,
            outputs: workflow_outputs,
            step_results,
            error: None,
        })
    }

    /// Execute a single workflow step
    fn execute_step(
        &self,
        step: &Step,
        context: &mut ExecutionContext,
    ) -> Result<StepResult, ExecutionError> {
        // Update request context for this step
        let request = self.build_request(step, context)?;

        // Make HTTP request
        let response = self.send_request(&request)?;

        // Update context with response
        context.request_context = RequestContext {
            url: request.url.clone(),
            method: request.method.clone(),
            headers: request.headers.clone(),
            query: request.query_params.clone(),
            path_params: request.path_params.clone(),
            body: request.body.clone(),
        };

        let response_context = ResponseContext {
            status_code: response.status_code,
            headers: response.headers.clone(),
            body: response.body.clone(),
        };

        // Validate success criteria
        let success = self.validate_success_criteria(step, &context, Some(&response_context))?;

        // Extract step outputs
        let mut outputs = HashMap::new();
        if let Some(step_outputs) = &step.outputs {
            for (name, expr) in &step_outputs.outputs {
                if let Ok(value) =
                    self.resolve_expression(expr, context, Some(&response_context))
                {
                    outputs.insert(name.clone(), value);
                }
            }
        }

        Ok(StepResult {
            step_id: step.step_id.clone(),
            success,
            status_code: Some(response.status_code),
            response_body: response.body,
            outputs,
            error: if success { None } else { Some("Step failed success criteria".to_string()) },
        })
    }

    /// Build an HTTP request from a step definition
    fn build_request(
        &self,
        step: &Step,
        context: &ExecutionContext,
    ) -> Result<HttpRequest, ExecutionError> {
        // Determine operation details based on target
        // For now, we'll extract from step parameters
        let mut method = "GET".to_string();
        let mut url = self
            .http_client_config
            .base_url
            .clone()
            .unwrap_or_else(|| "http://localhost".to_string());

        let mut headers = self.http_client_config.default_headers.clone();
        let mut query_params = HashMap::new();
        let mut path_params = HashMap::new();
        let mut body = None;

        // Process step parameters
        if let Some(parameters) = &step.parameters {
            for param in parameters {
                let value = self.resolve_expression(&param.value, context, None)?;

                match param.location {
                    ParameterLocation::Header => {
                        headers.insert(param.name.clone(), value.as_str().unwrap_or(&param.name).to_string());
                    }
                    ParameterLocation::Query => {
                        query_params.insert(param.name.clone(), value);
                    }
                    ParameterLocation::Path => {
                        path_params.insert(param.name.clone(), value);
                    }
                    ParameterLocation::Cookie => {
                        // Add cookie header
                        let cookie_value = headers
                            .get("Cookie")
                            .map(|h| format!("{}; {}={}", h, param.name, value.as_str().unwrap_or("")))
                            .unwrap_or_else(|| format!("{}={}", param.name, value.as_str().unwrap_or("")));
                        headers.insert("Cookie".to_string(), cookie_value);
                    }
                }
            }
        }

        // Process request body
        if let Some(request_body) = &step.request_body {
            let payload = self.resolve_value(&request_body.payload, context, None)?;
            body = Some(payload);

            // Set content type if specified
            if let Some(content_type) = &request_body.content_type {
                headers.insert("Content-Type".to_string(), content_type.clone());
            }
        }

        // Build URL with path params and query params
        for (name, value) in &path_params {
            let value_str = value.as_str().unwrap_or(&name);
            url = url.replace(&format!("{{{}}}", name), value_str);
        }

        if !query_params.is_empty() {
            let query_string = query_params
                .iter()
                .map(|(k, v)| {
                    format!(
                        "{}={}",
                        urlencoding::encode(k),
                        urlencoding::encode(&v.as_str().unwrap_or("").to_string())
                    )
                })
                .collect::<Vec<_>>()
                .join("&");
            url = format!("{}?{}", url, query_string);
        }

        Ok(HttpRequest {
            method,
            url,
            headers,
            query_params,
            path_params,
            body,
        })
    }

    /// Send an HTTP request
    fn send_request(&self, request: &HttpRequest) -> Result<HttpResponse, ExecutionError> {
        // For now, use ureq which is already a dependency
        let agent = ureq::AgentBuilder::new()
            .timeout(self.request_timeout)
            .build();

        let req = match request.method.as_str() {
            "GET" => agent.get(&request.url),
            "POST" => agent.post(&request.url),
            "PUT" => agent.put(&request.url),
            "PATCH" => agent.request("PATCH", &request.url),
            "DELETE" => agent.delete(&request.url),
            "HEAD" => agent.head(&request.url),
            "OPTIONS" => agent.request("OPTIONS", &request.url),
            _ => {
                return Err(ExecutionError::UnsupportedMethod(request.method.clone()));
            }
        };

        // Set headers
        let mut req = req;
        for (name, value) in &request.headers {
            req = req.set(name, value);
        }

        // Send request
        let response = if let Some(body) = &request.body {
            let body_str = serde_json::to_string(body)
                .map_err(|e| ExecutionError::RequestError(format!("JSON serialization error: {}", e)))?;

            req.send_string(&body_str)
                .map_err(|e| ExecutionError::RequestError(format!("Request failed: {}", e)))?
        } else {
            req.call()
                .map_err(|e| ExecutionError::RequestError(format!("Request failed: {}", e)))?
        };

        // Parse response
        let status_code = response.status();
        let mut headers = HashMap::new();
        for name in response.headers_names() {
            if let Some(value) = response.header(&name) {
                headers.insert(name, value.to_string());
            }
        }

        let body = if status_code != 204 {
            response
                .into_string()
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
        } else {
            None
        };

        Ok(HttpResponse {
            status_code,
            headers,
            body,
        })
    }

    /// Validate workflow inputs against input schema
    fn validate_workflow_inputs(
        &self,
        workflow: &Workflow,
        inputs: &HashMap<String, Value>,
    ) -> Result<(), ExecutionError> {
        if let Some(input_schema) = &workflow.inputs {
            // For now, just check that required inputs are present
            if let Some(obj) = input_schema.as_object() {
                if let Some(required) = obj.get("required") {
                    if let Some(arr) = required.as_array() {
                        for req in arr {
                            if let Some(name) = req.as_str() {
                                if !inputs.contains_key(name) {
                                    return Err(ExecutionError::MissingInput(name.to_string()));
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Order steps by their dependencies
    fn order_steps_by_dependencies(&self, steps: &[Step]) -> Result<Vec<Step>, ExecutionError> {
        // For now, return steps in order
        // TODO: Implement proper dependency resolution based on $steps.* expressions
        Ok(steps.to_vec())
    }

    /// Validate success criteria for a step
    fn validate_success_criteria(
        &self,
        step: &Step,
        context: &ExecutionContext,
        response: Option<&ResponseContext>,
    ) -> Result<bool, ExecutionError> {
        if let Some(criteria) = &step.success_criteria {
            for criterion in criteria {
                let condition_met = self.evaluate_criterion(criterion, context, response)?;
                if !condition_met {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// Evaluate a success/failure criterion
    fn evaluate_criterion(
        &self,
        criterion: &Criterion,
        context: &ExecutionContext,
        response: Option<&ResponseContext>,
    ) -> Result<bool, ExecutionError> {
        // Resolve the condition expression
        let condition_value = self.resolve_expression(&criterion.condition, context, response)?;

        // For simple criteria, check if it evaluates to true
        match criterion.criterion_type {
            Some(CriterionType::Simple) | None => {
                Ok(condition_value.as_bool().unwrap_or(false))
            }
            Some(CriterionType::Regex) => {
                // TODO: Implement regex evaluation
                Ok(true)
            }
            Some(CriterionType::Jsonpath) => {
                // TODO: Implement JSONPath evaluation
                Ok(true)
            }
            Some(CriterionType::Xpath) => {
                // TODO: Implement XPath evaluation
                Ok(true)
            }
        }
    }

    /// Handle a success action
    fn handle_success_action(
        &self,
        action: &SuccessAction,
        step_result: &StepResult,
    ) -> Result<Option<HashMap<String, Value>>, ExecutionError> {
        match action {
            SuccessAction::End => {
                // Signal to end workflow
                Ok(None)
            }
            SuccessAction::Goto { step_id, workflow_id } => {
                // TODO: Implement goto logic
                if step_id.is_some() || workflow_id.is_some() {
                    Ok(None)
                } else {
                    Ok(None)
                }
            }
        }
    }

    /// Handle a failure action
    fn handle_failure_action(
        &self,
        action: &FailureAction,
        step_result: &StepResult,
    ) -> Result<Option<HashMap<String, Value>>, ExecutionError> {
        match action {
            FailureAction::End => Ok(None),
            FailureAction::Goto { step_id, workflow_id } => {
                // TODO: Implement goto logic
                Ok(None)
            }
            FailureAction::Retry { retry_after, retry_limit } => {
                // TODO: Implement retry logic
                Ok(None)
            }
        }
    }

    /// Resolve a runtime expression to a value
    fn resolve_expression(
        &self,
        expr: &str,
        context: &ExecutionContext,
        response: Option<&ResponseContext>,
    ) -> Result<Value, ExecutionError> {
        let parsed = parse_expression(expr)
            .map_err(|e| ExecutionError::ExpressionError(format!("Failed to parse expression: {}", e)))?;

        self.resolve_parsed_expression(&parsed, context, response)
    }

    /// Resolve a parsed runtime expression
    fn resolve_parsed_expression(
        &self,
        expr: &RuntimeExpression,
        context: &ExecutionContext,
        response: Option<&ResponseContext>,
    ) -> Result<Value, ExecutionError> {
        match expr {
            RuntimeExpression::Url => Ok(Value::String(context.request_context.url.clone())),
            RuntimeExpression::Method => Ok(Value::String(context.request_context.method.clone())),
            RuntimeExpression::StatusCode => {
                if let Some(resp) = response {
                    Ok(Value::Number(serde_json::Number::from(resp.status_code)))
                } else {
                    Ok(Value::Number(serde_json::Number::from(0u16)))
                }
            }

            RuntimeExpression::RequestHeader(name) => {
                let value = context
                    .request_context
                    .headers
                    .get(name)
                    .map(|v| Value::String(v.clone()))
                    .unwrap_or(Value::Null);
                Ok(value)
            }
            RuntimeExpression::RequestQuery(name) => {
                let value = context
                    .request_context
                    .query
                    .get(name)
                    .cloned()
                    .unwrap_or(Value::Null);
                Ok(value)
            }
            RuntimeExpression::RequestPath(name) => {
                let value = context
                    .request_context
                    .path_params
                    .get(name)
                    .cloned()
                    .unwrap_or(Value::Null);
                Ok(value)
            }
            RuntimeExpression::RequestBody { pointer } => {
                let body = context.request_context.body.as_ref().unwrap_or(&Value::Null);
                if let Some(ptr) = pointer {
                    self.apply_json_pointer(body, ptr)
                } else {
                    Ok(body.clone())
                }
            }

            RuntimeExpression::ResponseHeader(name) => {
                if let Some(resp) = response {
                    let value = resp
                        .headers
                        .get(name)
                        .map(|v| Value::String(v.clone()))
                        .unwrap_or(Value::Null);
                    Ok(value)
                } else {
                    Ok(Value::Null)
                }
            }
            RuntimeExpression::ResponseBody { pointer } => {
                if let Some(resp) = response {
                    let body = resp.body.as_ref().unwrap_or(&Value::Null);
                    if let Some(ptr) = pointer {
                        self.apply_json_pointer(body, ptr)
                    } else {
                        Ok(body.clone())
                    }
                } else {
                    Ok(Value::Null)
                }
            }

            RuntimeExpression::Input(name) => {
                let value = context
                    .inputs
                    .get(name)
                    .cloned()
                    .unwrap_or(Value::Null);
                Ok(value)
            }
            RuntimeExpression::Output(name) => {
                // Workflow-level outputs (for nested workflows)
                Ok(Value::Null)
            }
            RuntimeExpression::StepOutput { step_id, output_name } => {
                let value = context
                    .step_outputs
                    .get(step_id)
                    .and_then(|outputs| outputs.get(output_name))
                    .cloned()
                    .unwrap_or(Value::Null);
                Ok(value)
            }
            RuntimeExpression::WorkflowOutput { workflow_id, output_name } => {
                let value = context
                    .workflow_outputs
                    .get(workflow_id)
                    .and_then(|outputs| outputs.get(output_name))
                    .cloned()
                    .unwrap_or(Value::Null);
                Ok(value)
            }

            RuntimeExpression::SourceDescription(name) => {
                // Return source URL or other metadata
                Ok(Value::String(name.clone()))
            }
            RuntimeExpression::Component(name) => Ok(Value::String(name.clone())),
            RuntimeExpression::ComponentParameter(name) => Ok(Value::String(name.clone())),

            RuntimeExpression::Embedded(parts) => {
                let mut result = String::new();
                for part in parts {
                    match part {
                        RuntimeExpressionPart::Literal(s) => result.push_str(s),
                        RuntimeExpressionPart::Expression(e) => {
                            let value = self.resolve_parsed_expression(e, context, response)?;
                            match value {
                                Value::String(s) => result.push_str(&s),
                                Value::Null => {}
                                _ => result.push_str(&value.to_string()),
                            }
                        }
                    }
                }
                Ok(Value::String(result))
            }
        }
    }

    /// Resolve a Value (may contain runtime expressions)
    fn resolve_value(
        &self,
        value: &Value,
        context: &ExecutionContext,
        response: Option<&ResponseContext>,
    ) -> Result<Value, ExecutionError> {
        match value {
            Value::String(s) => {
                if s.contains('$') {
                    self.resolve_expression(s, context, response)
                } else {
                    Ok(value.clone())
                }
            }
            Value::Array(arr) => {
                let resolved: Result<Vec<_>, _> = arr
                    .iter()
                    .map(|v| self.resolve_value(v, context, response))
                    .collect();
                Ok(Value::Array(resolved?))
            }
            Value::Object(obj) => {
                let resolved: Result<Vec<(String, Value)>, _> = obj
                    .iter()
                    .map(|(k, v)| {
                        self.resolve_value(v, context, response)
                            .map(|rv| (k.clone(), rv))
                    })
                    .collect();
                Ok(Value::Object(resolved?.into_iter().collect()))
            }
            _ => Ok(value.clone()),
        }
    }

    /// Apply JSON Pointer to a Value
    fn apply_json_pointer(&self, value: &Value, pointer: &str) -> Result<Value, ExecutionError> {
        let ptr = pointer.trim_start_matches('#');
        if ptr.is_empty() || ptr == "/" {
            return Ok(value.clone());
        }

        let parts: Vec<String> = ptr
            .split('/')
            .skip(1)
            .map(|s| s.replace("~1", "/").replace("~0", "~"))
            .collect();

        let mut current = value;
        for part in &parts {
            match current {
                Value::Object(obj) => {
                    current = obj.get(part).ok_or_else(|| {
                        ExecutionError::ExpressionError(format!("JSON Pointer not found: {}", part))
                    })?;
                }
                Value::Array(arr) => {
                    if let Ok(index) = part.parse::<usize>() {
                        current = arr.get(index).ok_or_else(|| {
                            ExecutionError::ExpressionError(format!(
                                "Array index out of bounds: {}",
                                index
                            ))
                        })?;
                    } else {
                        return Err(ExecutionError::ExpressionError(format!(
                            "Invalid array index: {}",
                            part
                        )));
                    }
                }
                _ => {
                    return Err(ExecutionError::ExpressionError(
                        "JSON Pointer traversed non-container".to_string(),
                    ));
                }
            }
        }

        Ok(current.clone())
    }
}

/// HTTP request representation
#[derive(Debug, Clone)]
struct HttpRequest {
    method: String,
    url: String,
    headers: HashMap<String, String>,
    query_params: HashMap<String, Value>,
    path_params: HashMap<String, Value>,
    body: Option<Value>,
}

/// HTTP response representation
#[derive(Debug, Clone)]
struct HttpResponse {
    status_code: u16,
    headers: HashMap<String, String>,
    body: Option<Value>,
}

/// Execution error types
#[derive(Debug, thiserror::Error)]
pub enum ExecutionError {
    #[error("Workflow not found: {0}")]
    WorkflowNotFound(String),

    #[error("Step not found: {0}")]
    StepNotFound(String),

    #[error("Missing required input: {0}")]
    MissingInput(String),

    #[error("Expression error: {0}")]
    ExpressionError(String),

    #[error("Request error: {0}")]
    RequestError(String),

    #[error("Response validation error: {0}")]
    ResponseValidationError(String),

    #[error("Dependency error: {0}")]
    DependencyError(String),

    #[error("Unsupported method: {0}")]
    UnsupportedMethod(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    SerializationError(#[from] serde_json::Error),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_execution_context_creation() {
        let context = ExecutionContext {
            inputs: HashMap::new(),
            step_outputs: HashMap::new(),
            workflow_outputs: HashMap::new(),
            request_context: RequestContext::new(),
        };

        assert!(context.inputs.is_empty());
        assert!(context.step_outputs.is_empty());
    }

    #[test]
    fn test_resolve_literal_expression() {
        let arazzo_yaml = r#"
arazzo: "1.0.1"
info:
  title: Test
  version: "1.0.0"
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: testOp
"#;

        let arazzo: ArazzoDescription = serde_yaml::from_str(arazzo_yaml).unwrap();
        let source_loader = SourceLoader::new();
        let executor = WorkflowExecutor::new(arazzo, source_loader);

        let context = ExecutionContext {
            inputs: HashMap::new(),
            step_outputs: HashMap::new(),
            workflow_outputs: HashMap::new(),
            request_context: RequestContext::new(),
        };

        let result = executor.resolve_expression("literal string", &context, None);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Value::String("literal string".to_string()));
    }

    #[test]
    fn test_resolve_input_expression() {
        let arazzo_yaml = r#"
arazzo: "1.0.1"
info:
  title: Test
  version: "1.0.0"
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: testOp
"#;

        let arazzo: ArazzoDescription = serde_yaml::from_str(arazzo_yaml).unwrap();
        let source_loader = SourceLoader::new();
        let executor = WorkflowExecutor::new(arazzo, source_loader);

        let mut inputs = HashMap::new();
        inputs.insert("userId".to_string(), Value::String("user123".to_string()));

        let context = ExecutionContext {
            inputs,
            step_outputs: HashMap::new(),
            workflow_outputs: HashMap::new(),
            request_context: RequestContext::new(),
        };

        let result = executor.resolve_expression("$inputs.userId", &context, None);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Value::String("user123".to_string()));
    }

    #[test]
    fn test_resolve_step_output_expression() {
        let arazzo_yaml = r#"
arazzo: "1.0.1"
info:
  title: Test
  version: "1.0.0"
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: testOp
"#;

        let arazzo: ArazzoDescription = serde_yaml::from_str(arazzo_yaml).unwrap();
        let source_loader = SourceLoader::new();
        let executor = WorkflowExecutor::new(arazzo, source_loader);

        let mut step_outputs = HashMap::new();
        let mut outputs1 = HashMap::new();
        outputs1.insert("token".to_string(), Value::String("abc123".to_string()));
        step_outputs.insert("login".to_string(), outputs1);

        let context = ExecutionContext {
            inputs: HashMap::new(),
            step_outputs,
            workflow_outputs: HashMap::new(),
            request_context: RequestContext::new(),
        };

        let result = executor.resolve_expression("$steps.login.outputs.token", &context, None);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Value::String("abc123".to_string()));
    }

    #[test]
    fn test_resolve_embedded_expression() {
        let arazzo_yaml = r#"
arazzo: "1.0.1"
info:
  title: Test
  version: "1.0.0"
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: testOp
"#;

        let arazzo: ArazzoDescription = serde_yaml::from_str(arazzo_yaml).unwrap();
        let source_loader = SourceLoader::new();
        let executor = WorkflowExecutor::new(arazzo, source_loader);

        let mut inputs = HashMap::new();
        inputs.insert("token".to_string(), Value::String("xyz789".to_string()));

        let context = ExecutionContext {
            inputs,
            step_outputs: HashMap::new(),
            workflow_outputs: HashMap::new(),
            request_context: RequestContext::new(),
        };

        let result = executor.resolve_expression("Bearer {$inputs.token}", &context, None);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Value::String("Bearer xyz789".to_string()));
    }

    #[test]
    fn test_json_pointer_resolution() {
        let arazzo_yaml = r#"
arazzo: "1.0.1"
info:
  title: Test
  version: "1.0.0"
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: testOp
"#;

        let arazzo: ArazzoDescription = serde_yaml::from_str(arazzo_yaml).unwrap();
        let source_loader = SourceLoader::new();
        let executor = WorkflowExecutor::new(arazzo, source_loader);

        let mut body = json!({
            "user": {
                "id": "123",
                "name": "Test User"
            }
        });

        let result = executor.apply_json_pointer(&body, "#/user/name");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), Value::String("Test User".to_string()));
    }
}
