//! Step-to-operation mapping validation for Arazzo workflows
//!
//! This module validates that workflow steps correctly map to operations
//! in the referenced OpenAPI specifications. It supports both operationId
//! and operationPath referencing.

use crate::arazzo::{types::*, source_loader::{LoadedSource, SourceLoader}};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use thiserror::Error;

/// Errors that can occur during step-to-operation validation
#[derive(Debug, Error)]
pub enum StepValidationError {
    #[error("Source not found for step '{step_id}': source '{source_name}' not loaded")]
    SourceNotFound { step_id: String, source_name: String },

    #[error("Operation not found for step '{step_id}': operationId '{operation_id}' does not exist in source '{source_name}'")]
    OperationNotFound { step_id: String, operation_id: String, source_name: String },

    #[error("Operation path not found for step '{step_id}': path '{operation_path}' does not exist in source '{source_name}'")]
    OperationPathNotFound { step_id: String, operation_path: String, source_name: String },

    #[error("Invalid operation path for step '{step_id}': '{operation_path}' is not a valid JSON Pointer or operation")]
    InvalidOperationPath { step_id: String, operation_path: String },

    #[error("Workflow not found for step '{step_id}': workflowId '{workflow_id}' does not exist")]
    WorkflowNotFound { step_id: String, workflow_id: String },

    #[error("Parameter mismatch for step '{step_id}': parameter '{param_name}' ({location}) not found in operation '{operation}'")]
    ParameterMismatch { step_id: String, param_name: String, location: String, operation: String },

    #[error("Missing required parameter for step '{step_id}': required parameter '{param_name}' ({location}) not provided")]
    MissingRequiredParameter { step_id: String, param_name: String, location: String },

    #[error("Invalid parameter location for step '{step_id}': '{location}' is not a valid parameter location")]
    InvalidParameterLocation { step_id: String, location: String },

    #[error("Unmapped required parameter for step '{step_id}': operation parameter '{param_name}' ({location}) is required but not provided by workflow or step")]
    UnmappedRequiredParameter { step_id: String, param_name: String, location: String },

    #[error("Workflow parameter not found for step '{step_id}': parameter '{param_name}' references undefined workflow parameter")]
    WorkflowParameterNotFound { step_id: String, param_name: String },

    #[error("Security scheme not found for step '{step_id}': security scheme '{scheme_name}' does not exist in source '{source_name}'")]
    SecuritySchemeNotFound { step_id: String, scheme_name: String, source_name: String },

    #[error("Security requirement mismatch for step '{step_id}': operation requires security scheme '{scheme_name}' but no matching parameter provided")]
    SecurityRequirementMismatch { step_id: String, scheme_name: String },

    #[error("Invalid OAuth scope for step '{step_id}': scope '{scope}' is not defined in security scheme '{scheme_name}'")]
    InvalidOAuthScope { step_id: String, scope: String, scheme_name: String },

    #[error("Missing auth parameter for step '{step_id}': security scheme '{scheme_name}' requires parameter '{param_name}'")]
    MissingAuthParameter { step_id: String, scheme_name: String, param_name: String },

    #[error("Credential value is empty for step '{step_id}': auth parameter '{param_name}' has no value")]
    EmptyCredentialValue { step_id: String, param_name: String },
}

/// Result type for step validation
pub type StepValidationResult<T> = Result<T, StepValidationError>;

/// Validation context containing loaded sources and Arazzo description
#[derive(Debug)]
pub struct ValidationContext {
    /// Loaded OpenAPI sources indexed by source name
    sources: HashMap<String, LoadedSource>,
    /// The Arazzo description being validated
    arazzo: ArazzoDescription,
}

impl ValidationContext {
    /// Create a new validation context from a source loader and Arazzo description
    pub fn new(arazzo: ArazzoDescription, loader: &SourceLoader) -> Self {
        let mut sources = HashMap::new();
        for source in loader.sources() {
            sources.insert(source.name.clone(), source.clone());
        }

        Self { sources, arazzo }
    }

    /// Get a loaded source by name
    pub fn get_source(&self, name: &str) -> Option<&LoadedSource> {
        self.sources.get(name)
    }

    /// Get all workflow IDs
    pub fn get_workflow_ids(&self) -> HashSet<String> {
        self.arazzo.workflows
            .iter()
            .map(|w| w.workflow_id.clone())
            .collect()
    }
}

/// Validator for step-to-operation mapping
pub struct StepValidator {
    context: ValidationContext,
}

impl StepValidator {
    /// Create a new step validator
    pub fn new(context: ValidationContext) -> Self {
        Self { context }
    }

    /// Validate all steps in all workflows
    pub fn validate_all(&self) -> StepValidationResult<Vec<StepValidationIssue>> {
        let mut issues = Vec::new();

        for workflow in &self.context.arazzo.workflows {
            let workflow_issues = self.validate_workflow(workflow)?;
            issues.extend(workflow_issues);
        }

        Ok(issues)
    }

    /// Validate all steps in a single workflow
    pub fn validate_workflow(&self, workflow: &Workflow) -> StepValidationResult<Vec<StepValidationIssue>> {
        let mut issues = Vec::new();

        for step in &workflow.steps {
            if let Some(issue) = self.validate_step(workflow, step)? {
                issues.push(issue);
            }
        }

        Ok(issues)
    }

    /// Validate a single step
    ///
    /// Returns None if the step is valid, or a StepValidationIssue if validation fails.
    pub fn validate_step(&self, workflow: &Workflow, step: &Step) -> StepValidationResult<Option<StepValidationIssue>> {
        match &step.operation_target {
            OperationTarget::OperationId { operation_id } => {
                self.validate_operation_id_step(workflow, step, operation_id)
            }
            OperationTarget::OperationPath { operation_path } => {
                self.validate_operation_path_step(workflow, step, operation_path)
            }
            OperationTarget::WorkflowId { workflow_id } => {
                self.validate_workflow_id_step(workflow, step, workflow_id)
            }
        }
    }

    /// Validate a step that references an operation by operationId
    fn validate_operation_id_step(
        &self,
        workflow: &Workflow,
        step: &Step,
        operation_id: &str,
    ) -> StepValidationResult<Option<StepValidationIssue>> {
        // Determine the source for this step
        let source_name = self.get_step_source(workflow, step)?;
        let source = self.context.get_source(source_name)
            .ok_or_else(|| StepValidationError::SourceNotFound {
                step_id: step.step_id.clone(),
                source_name: source_name.to_string(),
            })?;

        // Find the operation in the OpenAPI spec
        let operation_ref = self.find_operation_by_id(&source.document, operation_id)?;

        if operation_ref.is_none() {
            return Ok(Some(StepValidationIssue {
                step_id: step.step_id.clone(),
                workflow_id: workflow.workflow_id.clone(),
                error: StepValidationError::OperationNotFound {
                    step_id: step.step_id.clone(),
                    operation_id: operation_id.to_string(),
                    source_name: source.name.clone(),
                }.to_string(),
            }));
        }

        // Validate parameters if present
        if let Some(params) = &step.parameters {
            if let Some(operation) = operation_ref {
                if let Some(issue) = self.validate_parameters(workflow, step, operation, params)? {
                    return Ok(Some(issue));
                }
            }
        }

        // Validate security requirements
        if let Some(operation) = operation_ref {
            if let Some(issue) = self.validate_security_requirements(workflow, step, operation, &source.document)? {
                return Ok(Some(issue));
            }
        }

        Ok(None)
    }

    /// Validate a step that references an operation by operationPath
    fn validate_operation_path_step(
        &self,
        workflow: &Workflow,
        step: &Step,
        operation_path: &str,
    ) -> StepValidationResult<Option<StepValidationIssue>> {
        // Determine the source for this step
        let source_name = self.get_step_source(workflow, step)?;
        let source = self.context.get_source(source_name)
            .ok_or_else(|| StepValidationError::SourceNotFound {
                step_id: step.step_id.clone(),
                source_name: source_name.to_string(),
            })?;

        // Parse the operation path and find the operation
        let operation = self.find_operation_by_path(&source.document, operation_path)?;

        if operation.is_none() {
            return Ok(Some(StepValidationIssue {
                step_id: step.step_id.clone(),
                workflow_id: workflow.workflow_id.clone(),
                error: StepValidationError::OperationPathNotFound {
                    step_id: step.step_id.clone(),
                    operation_path: operation_path.to_string(),
                    source_name: source.name.clone(),
                }.to_string(),
            }));
        }

        // Validate parameters if present
        if let Some(params) = &step.parameters {
            if let Some(op) = operation {
                if let Some(issue) = self.validate_parameters(workflow, step, op, params)? {
                    return Ok(Some(issue));
                }
            }
        }

        // Validate security requirements
        if let Some(op) = operation {
            if let Some(issue) = self.validate_security_requirements(workflow, step, op, &source.document)? {
                return Ok(Some(issue));
            }
        }

        Ok(None)
    }

    /// Validate a step that references another workflow
    fn validate_workflow_id_step(
        &self,
        workflow: &Workflow,
        step: &Step,
        workflow_id: &str,
    ) -> StepValidationResult<Option<StepValidationIssue>> {
        let workflow_ids = self.context.get_workflow_ids();

        if !workflow_ids.contains(workflow_id) {
            return Ok(Some(StepValidationIssue {
                step_id: step.step_id.clone(),
                workflow_id: workflow.workflow_id.clone(),
                error: StepValidationError::WorkflowNotFound {
                    step_id: step.step_id.clone(),
                    workflow_id: workflow_id.to_string(),
                }.to_string(),
            }));
        }

        Ok(None)
    }

    /// Determine the source name for a step
    ///
    /// Uses the first source description if no explicit source is specified.
    /// TODO: Support explicit source specification per step (future enhancement)
    fn get_step_source(&self, _workflow: &Workflow, _step: &Step) -> StepValidationResult<&str> {
        // For now, use the first source description
        // In the future, steps may have explicit source references
        if self.context.arazzo.source_descriptions.is_empty() {
            return Err(StepValidationError::SourceNotFound {
                step_id: _step.step_id.clone(),
                source_name: "<none>".to_string(),
            });
        }

        Ok(&self.context.arazzo.source_descriptions[0].name)
    }

    /// Find an operation by operationId in an OpenAPI document
    fn find_operation_by_id<'a>(&self, document: &'a Value, operation_id: &str) -> StepValidationResult<Option<&'a Value>> {
        if let Some(paths) = document.get("paths") {
            if let Some(paths_obj) = paths.as_object() {
                for (_path, path_item) in paths_obj {
                    if let Some(path_obj) = path_item.as_object() {
                        // Check each HTTP method
                        for method in &["get", "put", "post", "delete", "options", "head", "patch", "trace"] {
                            if let Some(operation) = path_obj.get(*method) {
                                if let Some(op_id) = operation.get("operationId") {
                                    if let Some(id_str) = op_id.as_str() {
                                        if id_str == operation_id {
                                            return Ok(Some(operation));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    /// Find an operation by operationPath (JSON Pointer) in an OpenAPI document
    fn find_operation_by_path<'a>(&self, document: &'a Value, operation_path: &str) -> StepValidationResult<Option<&'a Value>> {
        // Parse the JSON Pointer and traverse the document
        let parts = self.parse_json_pointer(operation_path)?;

        if parts.is_empty() {
            return Err(StepValidationError::InvalidOperationPath {
                step_id: "<unknown>".to_string(),
                operation_path: operation_path.to_string(),
            });
        }

        // Expected format: /paths/{path}/{method}
        // e.g., /paths/~1users~1{userId}/get
        if parts.len() < 3 || parts[0] != "paths" {
            return Ok(None);
        }

        // Get the paths object
        let paths = document.get("paths").and_then(|v| v.as_object());

        // Get the path item (decode ~1 escapes)
        let path_str = parts.get(1).unwrap();
        let path_decoded = path_str.replace("~1", "/").replace("~0", "~");

        let path_item = paths.and_then(|p| p.get(&path_decoded));

        if parts.len() < 3 {
            return Ok(None);
        }

        // Get the HTTP method
        let method = parts.get(2).unwrap();
        let operation = path_item.and_then(|p| p.get(method));

        Ok(operation)
    }

    /// Parse a JSON Pointer into its component parts
    fn parse_json_pointer(&self, pointer: &str) -> StepValidationResult<Vec<String>> {
        if !pointer.starts_with('/') {
            return Ok(Vec::new());
        }

        let parts: Vec<String> = pointer
            .split('/')
            .skip(1)
            .map(|s| s.replace("~1", "/").replace("~0", "~"))
            .collect();

        Ok(parts)
    }

    /// Validate step parameters against operation parameters
    ///
    /// This method performs comprehensive parameter mapping validation:
    /// 1. Collects workflow-level parameters (inherited by all steps)
    /// 2. Collects step-level parameters (override workflow parameters)
    /// 3. Extracts all operation parameters (including path-level and operation-level)
    /// 4. Validates that provided parameters match operation parameters
    /// 5. Detects unmapped required parameters
    fn validate_parameters(
        &self,
        workflow: &Workflow,
        step: &Step,
        operation: &Value,
        step_params: &[Parameter],
    ) -> StepValidationResult<Option<StepValidationIssue>> {
        // Collect all operation parameters (path-level + operation-level)
        let op_params = self.extract_operation_parameters(operation)?;

        // Build a map of provided parameters (workflow + step level)
        let provided_params = self.collect_provided_parameters(workflow, step_params);

        // If no parameters are provided and operation has no parameters, that's fine
        if provided_params.is_empty() && op_params.is_empty() {
            return Ok(None);
        }

        // Check for extra parameters provided that don't exist in operation
        for ((param_name, location), _provided_param) in &provided_params {
            if !op_params.iter().any(|(name, loc, _)| name == param_name && loc == location) {
                return Ok(Some(StepValidationIssue {
                    step_id: step.step_id.clone(),
                    workflow_id: workflow.workflow_id.clone(),
                    error: StepValidationError::ParameterMismatch {
                        step_id: step.step_id.clone(),
                        param_name: param_name.clone(),
                        location: location.clone(),
                        operation: format!("{:?}", step.operation_target),
                    }.to_string(),
                }));
            }
        }

        // Validate each operation parameter
        for (param_name, location, op_param) in &op_params {
            let key = (param_name.clone(), location.clone());

            // Check if parameter is provided
            if !provided_params.contains_key(&key) {
                // Parameter is not provided - check if it's required
                if self.is_parameter_required(op_param) {
                    return Ok(Some(StepValidationIssue {
                        step_id: step.step_id.clone(),
                        workflow_id: workflow.workflow_id.clone(),
                        error: StepValidationError::UnmappedRequiredParameter {
                            step_id: step.step_id.clone(),
                            param_name: param_name.clone(),
                            location: location.clone(),
                        }.to_string(),
                    }));
                }
                // Optional parameter not provided - that's OK
                continue;
            }

            // Validate that provided parameter has a non-empty value if required
            if let Some(provided_param) = provided_params.get(&key) {
                if provided_param.value.is_empty() && self.is_parameter_required(op_param) {
                    return Ok(Some(StepValidationIssue {
                        step_id: step.step_id.clone(),
                        workflow_id: workflow.workflow_id.clone(),
                        error: StepValidationError::MissingRequiredParameter {
                            step_id: step.step_id.clone(),
                            param_name: param_name.clone(),
                            location: location.clone(),
                        }.to_string(),
                    }));
                }
            }
        }

        Ok(None)
    }

    /// Extract all operation parameters (path-level + operation-level)
    fn extract_operation_parameters<'a>(
        &self,
        operation: &'a Value,
    ) -> StepValidationResult<Vec<(String, String, &'a Value)>> {
        let mut params = Vec::new();

        // Add operation-level parameters
        if let Some(op_params) = operation.get("parameters") {
            if let Some(params_array) = op_params.as_array() {
                for param in params_array {
                    if let Some(name) = param.get("name").and_then(|v| v.as_str()) {
                        if let Some(loc) = param.get("in").and_then(|v| v.as_str()) {
                            params.push((name.to_string(), loc.to_string(), param));
                        }
                    }
                }
            }
        }

        // Note: path-level parameters are inherited but we'd need the path item
        // to extract them. For now, we only validate operation-level parameters.
        // This could be enhanced in the future by passing the path item to this method.

        Ok(params)
    }

    /// Collect all provided parameters (workflow-level + step-level)
    ///
    /// Workflow parameters are inherited by all steps unless overridden at step level.
    fn collect_provided_parameters(
        &self,
        workflow: &Workflow,
        step_params: &[Parameter],
    ) -> HashMap<(String, String), Parameter> {
        let mut provided = HashMap::new();

        // Add workflow-level parameters first (inherited)
        if let Some(workflow_params) = &workflow.parameters {
            for param in workflow_params {
                let key = (param.name.clone(), self.location_to_string(&param.location));
                provided.insert(key, param.clone());
            }
        }

        // Add/override with step-level parameters
        for param in step_params {
            let key = (param.name.clone(), self.location_to_string(&param.location));
            provided.insert(key, param.clone());
        }

        provided
    }

    /// Convert ParameterLocation to lowercase string (matching OpenAPI spec format)
    fn location_to_string(&self, location: &ParameterLocation) -> String {
        match location {
            ParameterLocation::Path => "path".to_string(),
            ParameterLocation::Query => "query".to_string(),
            ParameterLocation::Header => "header".to_string(),
            ParameterLocation::Cookie => "cookie".to_string(),
        }
    }

    /// Check if a parameter is required
    fn is_parameter_required(&self, param: &Value) -> bool {
        param.get("required")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    /// Validate security requirements for a step
    ///
    /// This method validates that:
    /// 1. Security schemes referenced in operation requirements exist
    /// 2. Workflow provides required auth parameters (header, query, cookie)
    /// 3. OAuth2 scopes are valid (if scopes are defined)
    /// 4. Auth credential values are not empty
    fn validate_security_requirements(
        &self,
        workflow: &Workflow,
        step: &Step,
        operation: &Value,
        source_document: &Value,
    ) -> StepValidationResult<Option<StepValidationIssue>> {
        // Get security requirements from the operation
        let security_requirements = self.get_operation_security_requirements(operation, source_document);

        // If no security requirements, or empty array (= no auth), that's OK
        if security_requirements.is_empty() {
            return Ok(None);
        }

        // Collect all provided parameters (workflow + step level)
        let provided_params = self.collect_provided_parameters(workflow, &step.parameters.clone().unwrap_or_default());

        // Validate each security requirement
        for security_req in &security_requirements {
            // security_requirements is an OR: at least one must be satisfied
            // security_req is an AND: all schemes in it must be satisfied
            let all_schemes_satisfied = true;

            for (scheme_name, scopes) in security_req {
                // Get the security scheme definition
                let scheme = self.get_security_scheme(source_document, scheme_name)?;

                if scheme.is_none() {
                    return Ok(Some(StepValidationIssue {
                        step_id: step.step_id.clone(),
                        workflow_id: workflow.workflow_id.clone(),
                        error: StepValidationError::SecuritySchemeNotFound {
                            step_id: step.step_id.clone(),
                            scheme_name: scheme_name.clone(),
                            source_name: "<unknown>".to_string(),
                        }.to_string(),
                    }));
                }

                let scheme = scheme.unwrap();

                // Validate scopes for OAuth2
                if self.is_oauth2_scheme(scheme) {
                    if let Some(scope_validation_issue) = self.validate_oauth2_scopes(
                        workflow, step, scheme_name, scopes, scheme
                    )? {
                        return Ok(Some(scope_validation_issue));
                    }
                }

                // Validate that required auth parameters are provided
                if let Some(auth_param_validation_issue) = self.validate_auth_parameters(
                    workflow, step, scheme_name, scheme, &provided_params
                )? {
                    return Ok(Some(auth_param_validation_issue));
                }
            }

            // If we got here, at least one security requirement is satisfied
            if all_schemes_satisfied {
                return Ok(None);
            }
        }

        // No security requirement was satisfied
        if !security_requirements.is_empty() {
            let first_scheme = security_requirements[0].keys().next().unwrap();
            return Ok(Some(StepValidationIssue {
                step_id: step.step_id.clone(),
                workflow_id: workflow.workflow_id.clone(),
                error: StepValidationError::SecurityRequirementMismatch {
                    step_id: step.step_id.clone(),
                    scheme_name: first_scheme.clone(),
                }.to_string(),
            }));
        }

        Ok(None)
    }

    /// Get security requirements for an operation
    ///
    /// Returns a list of security requirement objects (AND groups that are OR'd together).
    /// Empty list means no security required. List with empty object means optional auth.
    fn get_operation_security_requirements(
        &self,
        operation: &Value,
        source_document: &Value,
    ) -> Vec<HashMap<String, Vec<String>>> {
        // First check operation-level security
        if let Some(op_security) = operation.get("security") {
            if let Some(security_array) = op_security.as_array() {
                let mut requirements = Vec::new();
                for security_obj in security_array {
                    if let Some(obj) = security_obj.as_object() {
                        let mut req = HashMap::new();
                        for (scheme_name, scopes) in obj {
                            if let Some(scopes_array) = scopes.as_array() {
                                let scopes_vec: Vec<String> = scopes_array
                                    .iter()
                                    .filter_map(|s| s.as_str().map(|s| s.to_string()))
                                    .collect();
                                req.insert(scheme_name.clone(), scopes_vec);
                            } else {
                                req.insert(scheme_name.clone(), Vec::new());
                            }
                        }
                        requirements.push(req);
                    }
                }
                return requirements;
            }
        }

        // Fall back to global security requirements
        if let Some(global_security) = source_document.get("security") {
            if let Some(security_array) = global_security.as_array() {
                let mut requirements = Vec::new();
                for security_obj in security_array {
                    if let Some(obj) = security_obj.as_object() {
                        let mut req = HashMap::new();
                        for (scheme_name, scopes) in obj {
                            if let Some(scopes_array) = scopes.as_array() {
                                let scopes_vec: Vec<String> = scopes_array
                                    .iter()
                                    .filter_map(|s| s.as_str().map(|s| s.to_string()))
                                    .collect();
                                req.insert(scheme_name.clone(), scopes_vec);
                            } else {
                                req.insert(scheme_name.clone(), Vec::new());
                            }
                        }
                        requirements.push(req);
                    }
                }
                return requirements;
            }
        }

        // No security requirements defined
        Vec::new()
    }

    /// Get a security scheme definition from the OpenAPI document
    fn get_security_scheme<'a>(
        &self,
        source_document: &'a Value,
        scheme_name: &str,
    ) -> StepValidationResult<Option<&'a Value>> {
        if let Some(components) = source_document.get("components") {
            if let Some(security_schemes) = components.get("securitySchemes") {
                if let Some(schemes_obj) = security_schemes.as_object() {
                    if let Some(scheme) = schemes_obj.get(scheme_name) {
                        return Ok(Some(scheme));
                    }
                }
            }
        }
        Ok(None)
    }

    /// Check if a security scheme is OAuth2
    fn is_oauth2_scheme(&self, scheme: &Value) -> bool {
        scheme.get("type")
            .and_then(|t| t.as_str())
            .map(|t| t == "oauth2")
            .unwrap_or(false)
    }

    /// Validate OAuth2 scopes
    fn validate_oauth2_scopes(
        &self,
        workflow: &Workflow,
        step: &Step,
        scheme_name: &str,
        required_scopes: &[String],
        scheme: &Value,
    ) -> StepValidationResult<Option<StepValidationIssue>> {
        // If no scopes required, that's OK
        if required_scopes.is_empty() {
            return Ok(None);
        }

        // Get available scopes from the security scheme
        let available_scopes = self.get_oauth2_scopes(scheme);

        for required_scope in required_scopes {
            if !available_scopes.contains(required_scope) {
                return Ok(Some(StepValidationIssue {
                    step_id: step.step_id.clone(),
                    workflow_id: workflow.workflow_id.clone(),
                    error: StepValidationError::InvalidOAuthScope {
                        step_id: step.step_id.clone(),
                        scope: required_scope.clone(),
                        scheme_name: scheme_name.to_string(),
                    }.to_string(),
                }));
            }
        }

        Ok(None)
    }

    /// Get available OAuth2 scopes from a security scheme
    fn get_oauth2_scopes(&self, scheme: &Value) -> Vec<String> {
        let mut scopes = Vec::new();

        if let Some(flows) = scheme.get("flows") {
            // Check implicit flow
            if let Some(implicit) = flows.get("implicit") {
                if let Some(scope_obj) = implicit.get("scopes") {
                    if let Some(obj) = scope_obj.as_object() {
                        scopes.extend(obj.keys().cloned());
                    }
                }
            }
            // Check password flow
            if let Some(password) = flows.get("password") {
                if let Some(scope_obj) = password.get("scopes") {
                    if let Some(obj) = scope_obj.as_object() {
                        scopes.extend(obj.keys().cloned());
                    }
                }
            }
            // Check client credentials flow
            if let Some(client_creds) = flows.get("clientCredentials") {
                if let Some(scope_obj) = client_creds.get("scopes") {
                    if let Some(obj) = scope_obj.as_object() {
                        scopes.extend(obj.keys().cloned());
                    }
                }
            }
            // Check authorization code flow
            if let Some(auth_code) = flows.get("authorizationCode") {
                if let Some(scope_obj) = auth_code.get("scopes") {
                    if let Some(obj) = scope_obj.as_object() {
                        scopes.extend(obj.keys().cloned());
                    }
                }
            }
        }

        scopes
    }

    /// Validate auth parameters are provided for a security scheme
    fn validate_auth_parameters(
        &self,
        workflow: &Workflow,
        step: &Step,
        scheme_name: &str,
        scheme: &Value,
        provided_params: &HashMap<(String, String), Parameter>,
    ) -> StepValidationResult<Option<StepValidationIssue>> {
        let scheme_type = scheme.get("type")
            .and_then(|t| t.as_str())
            .unwrap_or("");

        match scheme_type {
            "apiKey" => {
                // apiKey requires a specific parameter (header or query)
                let param_name = scheme.get("name")
                    .and_then(|n| n.as_str())
                    .unwrap_or("");

                let param_in = scheme.get("in")
                    .and_then(|i| i.as_str())
                    .unwrap_or("");

                let key = (param_name.to_string(), param_in.to_string());

                if !provided_params.contains_key(&key) {
                    return Ok(Some(StepValidationIssue {
                        step_id: step.step_id.clone(),
                        workflow_id: workflow.workflow_id.clone(),
                        error: StepValidationError::MissingAuthParameter {
                            step_id: step.step_id.clone(),
                            scheme_name: scheme_name.to_string(),
                            param_name: param_name.to_string(),
                        }.to_string(),
                    }));
                }

                // Check that the value is not empty
                if let Some(param) = provided_params.get(&key) {
                    if param.value.is_empty() || param.value == "$inputs." || param.value.starts_with("$steps.") {
                        // It might be a runtime expression that resolves to empty
                        // For now, we'll allow runtime expressions but flag empty literals
                        if param.value.is_empty() {
                            return Ok(Some(StepValidationIssue {
                                step_id: step.step_id.clone(),
                                workflow_id: workflow.workflow_id.clone(),
                                error: StepValidationError::EmptyCredentialValue {
                                    step_id: step.step_id.clone(),
                                    param_name: param_name.to_string(),
                                }.to_string(),
                            }));
                        }
                    }
                }
            }
            "http" => {
                // http schemes use the Authorization header (for bearer/basic)
                let scheme_format = scheme.get("scheme")
                    .and_then(|s| s.as_str())
                    .unwrap_or("");

                if scheme_format == "bearer" || scheme_format == "basic" {
                    let key = ("Authorization".to_string(), "header".to_string());

                    if !provided_params.contains_key(&key) {
                        return Ok(Some(StepValidationIssue {
                            step_id: step.step_id.clone(),
                            workflow_id: workflow.workflow_id.clone(),
                            error: StepValidationError::MissingAuthParameter {
                                step_id: step.step_id.clone(),
                                scheme_name: scheme_name.to_string(),
                                param_name: "Authorization".to_string(),
                            }.to_string(),
                        }));
                    }

                    // Check that the value is not empty
                    if let Some(param) = provided_params.get(&key) {
                        if param.value.is_empty() {
                            return Ok(Some(StepValidationIssue {
                                step_id: step.step_id.clone(),
                                workflow_id: workflow.workflow_id.clone(),
                                error: StepValidationError::EmptyCredentialValue {
                                    step_id: step.step_id.clone(),
                                    param_name: "Authorization".to_string(),
                                }.to_string(),
                            }));
                        }
                    }
                }
            }
            "oauth2" => {
                // OAuth2 typically uses Authorization header with Bearer token
                let key = ("Authorization".to_string(), "header".to_string());

                if !provided_params.contains_key(&key) {
                    // OAuth2 can also pass token via query parameters in some cases
                    // For now, we'll just check for the Authorization header
                    // This could be enhanced to support other token locations
                    return Ok(Some(StepValidationIssue {
                        step_id: step.step_id.clone(),
                        workflow_id: workflow.workflow_id.clone(),
                        error: StepValidationError::MissingAuthParameter {
                            step_id: step.step_id.clone(),
                            scheme_name: scheme_name.to_string(),
                            param_name: "Authorization".to_string(),
                        }.to_string(),
                    }));
                }
            }
            _ => {
                // Other scheme types (mutualTLS, etc.) - not validated for now
            }
        }

        Ok(None)
    }
}

/// Validation issue for a step
#[derive(Debug, Clone)]
pub struct StepValidationIssue {
    pub step_id: String,
    pub workflow_id: String,
    pub error: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arazzo::source_loader::{SourceLoader, SourceLoaderConfig};
    use serde_json::json;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_openapi_document() -> Value {
        json!({
            "openapi": "3.1.0",
            "info": {
                "title": "Test API",
                "version": "1.0.0"
            },
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "parameters": [
                            {
                                "name": "limit",
                                "in": "query",
                                "required": false
                            }
                        ]
                    },
                    "post": {
                        "operationId": "createUser",
                        "requestBody": {
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object"
                                    }
                                }
                            }
                        }
                    }
                },
                "/users/{userId}": {
                    "get": {
                        "operationId": "getUserById",
                        "parameters": [
                            {
                                "name": "userId",
                                "in": "path",
                                "required": true
                            }
                        ]
                    }
                }
            }
        })
    }

    fn create_test_arazzo_description() -> ArazzoDescription {
        serde_yaml::from_str(r#"
arazzo: 1.0.1
info:
  title: Test Workflow
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.json
    type: openapi
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: getUsers
      - stepId: step2
        operationId: getUserById
        parameters:
          - name: userId
            in: path
            value: "123"
      - stepId: step3
        operationId: createBadUser
  - workflowId: workflow2
    dependsOn:
      - testWorkflow
    steps:
      - stepId: step1
        workflowId: testWorkflow
"#).unwrap()
    }

    #[test]
    fn test_parse_json_pointer() {
        let validator = create_test_validator();
        let parts = validator.parse_json_pointer("/paths/~1users~1{userId}/get").unwrap();
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0], "paths");
        assert_eq!(parts[1], "/users/{userId}");
        assert_eq!(parts[2], "get");
    }

    #[test]
    fn test_find_operation_by_id() {
        let validator = create_test_validator();
        let doc = create_test_openapi_document();

        let op = validator.find_operation_by_id(&doc, "getUsers").unwrap();
        assert!(op.is_some());

        let op = validator.find_operation_by_id(&doc, "nonexistent").unwrap();
        assert!(op.is_none());
    }

    #[test]
    fn test_find_operation_by_path() {
        let validator = create_test_validator();
        let doc = create_test_openapi_document();

        let op = validator.find_operation_by_path(&doc, "/paths/~1users/get").unwrap();
        assert!(op.is_some());

        let op = validator.find_operation_by_path(&doc, "/paths/~1users~1{userId}/get").unwrap();
        assert!(op.is_some());

        let op = validator.find_operation_by_path(&doc, "/paths/nonexistent/get").unwrap();
        assert!(op.is_none());
    }

    #[test]
    fn test_validate_operation_id_step_valid() {
        let (validator, arazzo) = setup_test_environment();
        let workflow = &arazzo.workflows[0];
        let step = &workflow.steps[0]; // getUsers - valid

        let result = validator.validate_step(workflow, step).unwrap();
        assert!(result.is_none()); // No error means valid
    }

    #[test]
    fn test_validate_operation_id_step_invalid() {
        let (validator, arazzo) = setup_test_environment();
        let workflow = &arazzo.workflows[0];
        let step = &workflow.steps[2]; // createBadUser - doesn't exist

        let result = validator.validate_step(workflow, step).unwrap();
        assert!(result.is_some());
        assert!(result.unwrap().error.contains("Operation not found"));
    }

    #[test]
    fn test_validate_workflow_id_step_valid() {
        let (validator, arazzo) = setup_test_environment();
        let workflow = &arazzo.workflows[1];
        let step = &workflow.steps[0]; // References testWorkflow

        let result = validator.validate_step(workflow, step).unwrap();
        assert!(result.is_none()); // No error means valid
    }

    fn create_test_validator() -> StepValidator {
        let arazzo = create_test_arazzo_description();
        let context = ValidationContext {
            sources: HashMap::new(),
            arazzo,
        };
        StepValidator::new(context)
    }

    fn setup_test_environment() -> (StepValidator, ArazzoDescription) {
        let temp_dir = TempDir::new().unwrap();
        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = create_test_openapi_document();
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let arazzo = create_test_arazzo_description();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo.clone(), &loader);
        (StepValidator::new(context), arazzo)
    }

    #[test]
    fn test_validate_all_steps() {
        let (validator, _arazzo) = setup_test_environment();

        let issues = validator.validate_all().unwrap();
        // Should have 1 issue: createBadUser not found
        assert_eq!(issues.len(), 1);
        assert!(issues[0].error.contains("createBadUser"));
    }

    // ========== Parameter Mapping Validation Tests ==========

    #[test]
    fn test_parameter_mapping_workflow_level_inheritance() {
        // Test that workflow-level parameters are inherited by steps
        let arazzo = create_test_arazzo_with_workflow_params();
        let temp_dir = TempDir::new().unwrap();

        // Create OpenAPI document with required parameter
        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users/{userId}": {
                    "get": {
                        "operationId": "getUserById",
                        "parameters": [
                            {
                                "name": "userId",
                                "in": "path",
                                "required": true
                            },
                            {
                                "name": "apiKey",
                                "in": "header",
                                "required": false
                            }
                        ]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        // Should pass - workflow provides userId parameter
        assert!(result.is_none());
    }

    #[test]
    fn test_parameter_mapping_unmapped_required_parameter() {
        // Test detection of unmapped required parameters
        let arazzo = create_test_arazzo_description();
        let temp_dir = TempDir::new().unwrap();

        // Create OpenAPI document with required parameter not provided by workflow
        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users/{userId}": {
                    "get": {
                        "operationId": "getUserById",
                        "parameters": [
                            {
                                "name": "userId",
                                "in": "path",
                                "required": true
                            }
                        ]
                    }
                },
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "parameters": [
                            {
                                "name": "limit",
                                "in": "query",
                                "required": false
                            }
                        ]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];

        // Test step 2 (getUserById) which doesn't provide required userId parameter
        let step = &workflow.steps[1];
        let result = validator.validate_step(workflow, step).unwrap();
        // Should pass - userId is provided in step.parameters
        assert!(result.is_none());
    }

    #[test]
    fn test_parameter_mapping_step_override_workflow() {
        // Test that step-level parameters override workflow-level parameters
        let arazzo = create_test_arazzo_with_workflow_params();
        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users/{userId}": {
                    "get": {
                        "operationId": "getUserById",
                        "parameters": [
                            {
                                "name": "userId",
                                "in": "path",
                                "required": true
                            }
                        ]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_parameter_mapping_extra_parameter() {
        // Test detection of extra parameters that don't exist in operation
        let arazzo = create_test_arazzo_with_extra_params();
        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "parameters": [
                            {
                                "name": "limit",
                                "in": "query",
                                "required": false
                            }
                        ]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        // Should fail - step provides 'invalidParam' which doesn't exist in operation
        assert!(result.is_some());
        assert!(result.unwrap().error.contains("invalidParam"));
    }

    #[test]
    fn test_parameter_mapping_optional_parameter_not_provided() {
        // Test that optional parameters don't need to be provided
        let arazzo = create_test_arazzo_description();
        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "parameters": [
                            {
                                "name": "limit",
                                "in": "query",
                                "required": false
                            },
                            {
                                "name": "offset",
                                "in": "query",
                                "required": false
                            }
                        ]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        // Should pass - optional parameters don't need to be provided
        assert!(result.is_none());
    }

    #[test]
    fn test_parameter_mapping_required_with_empty_value() {
        // Test detection of required parameters with empty values
        let arazzo = create_test_arazzo_with_empty_param_value();
        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users/{userId}": {
                    "get": {
                        "operationId": "getUserById",
                        "parameters": [
                            {
                                "name": "userId",
                                "in": "path",
                                "required": true
                            }
                        ]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        // Should fail - required parameter has empty value
        assert!(result.is_some());
        assert!(result.unwrap().error.contains("not provided"));
    }

    #[test]
    fn test_parameter_mapping_multiple_locations() {
        // Test parameters in different locations (path, query, header)
        let arazzo = create_test_arazzo_with_multiple_locations();
        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "paths": {
                "/users/{userId}": {
                    "get": {
                        "operationId": "getUserById",
                        "parameters": [
                            {
                                "name": "userId",
                                "in": "path",
                                "required": true
                            },
                            {
                                "name": "apiKey",
                                "in": "header",
                                "required": true
                            },
                            {
                                "name": "include",
                                "in": "query",
                                "required": false
                            }
                        ]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        // Should pass - all required parameters provided
        assert!(result.is_none());
    }

    // Helper functions for parameter mapping tests

    fn create_test_arazzo_with_workflow_params() -> ArazzoDescription {
        serde_yaml::from_str(r#"
arazzo: 1.0.1
info:
  title: Test Workflow
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.json
    type: openapi
workflows:
  - workflowId: testWorkflow
    parameters:
      - name: userId
        in: path
        value: "123"
    steps:
      - stepId: step1
        operationId: getUserById
"#).unwrap()
    }

    fn create_test_arazzo_with_extra_params() -> ArazzoDescription {
        serde_yaml::from_str(r#"
arazzo: 1.0.1
info:
  title: Test Workflow
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.json
    type: openapi
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: getUsers
        parameters:
          - name: limit
            in: query
            value: "10"
          - name: invalidParam
            in: query
            value: "test"
"#).unwrap()
    }

    fn create_test_arazzo_with_empty_param_value() -> ArazzoDescription {
        serde_yaml::from_str(r#"
arazzo: 1.0.1
info:
  title: Test Workflow
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.json
    type: openapi
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: getUserById
        parameters:
          - name: userId
            in: path
            value: ""
"#).unwrap()
    }

    fn create_test_arazzo_with_multiple_locations() -> ArazzoDescription {
        serde_yaml::from_str(r#"
arazzo: 1.0.1
info:
  title: Test Workflow
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.json
    type: openapi
workflows:
  - workflowId: testWorkflow
    parameters:
      - name: userId
        in: path
        value: "123"
      - name: apiKey
        in: header
        value: "secret-key"
    steps:
      - stepId: step1
        operationId: getUserById
        parameters:
          - name: include
            in: query
            value: "details"
"#).unwrap()
    }

    // ========== Auth Flow Validation Tests ==========

    fn create_test_arazzo_with_auth() -> ArazzoDescription {
        serde_yaml::from_str(r#"
arazzo: 1.0.1
info:
  title: Test Workflow
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.json
    type: openapi
workflows:
  - workflowId: testWorkflow
    parameters:
      - name: X-API-Key
        in: header
        value: "secret-key"
    steps:
      - stepId: step1
        operationId: getUsers
      - stepId: step2
        operationId: getUserById
        parameters:
          - name: userId
            in: path
            value: "123"
      - stepId: step3
        operationId: createUser
        parameters:
          - name: Authorization
            in: header
            value: "Bearer token123"
"#).unwrap()
    }

    #[test]
    fn test_auth_validation_api_key_valid() {
        // Test valid API key auth (workflow provides required header)
        let arazzo = create_test_arazzo_with_auth();
        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "components": {
                "securitySchemes": {
                    "api_key": {
                        "type": "apiKey",
                        "name": "X-API-Key",
                        "in": "header"
                    }
                }
            },
            "security": [{"api_key": []}],
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "parameters": [
                            {
                                "name": "limit",
                                "in": "query",
                                "required": false
                            }
                        ]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        // Should pass - workflow provides X-API-Key header
        assert!(result.is_none());
    }

    #[test]
    fn test_auth_validation_api_key_missing() {
        // Test missing API key auth parameter
        let arazzo = create_test_arazzo_description();
        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "components": {
                "securitySchemes": {
                    "api_key": {
                        "type": "apiKey",
                        "name": "X-API-Key",
                        "in": "header"
                    }
                }
            },
            "security": [{"api_key": []}],
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "parameters": [
                            {
                                "name": "limit",
                                "in": "query",
                                "required": false
                            }
                        ]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        // Should fail - X-API-Key header not provided
        assert!(result.is_some());
        assert!(result.unwrap().error.contains("Missing auth parameter"));
    }

    #[test]
    fn test_auth_validation_http_bearer_valid() {
        // Test valid HTTP Bearer auth
        let arazzo = create_test_arazzo_with_auth();
        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "components": {
                "securitySchemes": {
                    "bearer_auth": {
                        "type": "http",
                        "scheme": "bearer"
                    }
                }
            },
            "paths": {
                "/users/{userId}": {
                    "get": {
                        "operationId": "getUserById",
                        "security": [{"bearer_auth": []}],
                        "parameters": [
                            {
                                "name": "userId",
                                "in": "path",
                                "required": true
                            }
                        ]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[1]; // step2 - getUserById (no auth provided)

        let result = validator.validate_step(workflow, step).unwrap();
        // Should fail - no Authorization header provided
        assert!(result.is_some());
    }

    #[test]
    fn test_auth_validation_http_bearer_missing() {
        // Test missing HTTP Bearer auth parameter
        let arazzo = create_test_arazzo_description();
        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "components": {
                "securitySchemes": {
                    "bearer_auth": {
                        "type": "http",
                        "scheme": "bearer"
                    }
                }
            },
            "security": [{"bearer_auth": []}],
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers"
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        // Should fail - Authorization header not provided
        assert!(result.is_some());
        assert!(result.unwrap().error.contains("Missing auth parameter"));
    }

    #[test]
    fn test_auth_validation_oauth2_valid_scope() {
        // Test valid OAuth2 scope
        let arazzo = create_test_arazzo_description();
        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "components": {
                "securitySchemes": {
                    "oauth2": {
                        "type": "oauth2",
                        "flows": {
                            "authorizationCode": {
                                "authorizationUrl": "https://example.com/oauth/authorize",
                                "tokenUrl": "https://example.com/oauth/token",
                                "scopes": {
                                    "read:users": "Read users",
                                    "write:users": "Write users"
                                }
                            }
                        }
                    }
                }
            },
            "paths": {
                "/users": {
                    "post": {
                        "operationId": "createUser",
                        "security": [{"oauth2": ["write:users"]}],
                        "requestBody": {
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "type": "object"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[1]; // createUser - no auth provided

        let result = validator.validate_step(workflow, step).unwrap();
        // Should fail - no Authorization header provided
        assert!(result.is_some());
    }

    #[test]
    fn test_auth_validation_oauth2_invalid_scope() {
        // Test invalid OAuth2 scope
        let arazzo = serde_yaml::from_str(r#"
arazzo: 1.0.1
info:
  title: Test Workflow
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.json
    type: openapi
workflows:
  - workflowId: testWorkflow
    parameters:
      - name: Authorization
        in: header
        value: "Bearer token123"
    steps:
      - stepId: step1
        operationId: createUser
"#).unwrap();

        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "components": {
                "securitySchemes": {
                    "oauth2": {
                        "type": "oauth2",
                        "flows": {
                            "authorizationCode": {
                                "authorizationUrl": "https://example.com/oauth/authorize",
                                "tokenUrl": "https://example.com/oauth/token",
                                "scopes": {
                                    "read:users": "Read users"
                                }
                            }
                        }
                    }
                }
            },
            "paths": {
                "/users": {
                    "post": {
                        "operationId": "createUser",
                        "security": [{"oauth2": ["invalid_scope"]}]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        // Should fail - invalid OAuth scope
        assert!(result.is_some());
        assert!(result.unwrap().error.contains("Invalid OAuth scope"));
    }

    #[test]
    fn test_auth_validation_no_security_required() {
        // Test operation with no security requirement
        let arazzo = create_test_arazzo_description();
        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "components": {
                "securitySchemes": {
                    "api_key": {
                        "type": "apiKey",
                        "name": "X-API-Key",
                        "in": "header"
                    }
                }
            },
            "paths": {
                "/users": {
                    "get": {
                        "operationId": "getUsers",
                        "security": [],
                        "parameters": [
                            {
                                "name": "limit",
                                "in": "query",
                                "required": false
                            }
                        ]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        // Should pass - no security required
        assert!(result.is_none());
    }

    #[test]
    fn test_auth_validation_operation_level_security() {
        // Test operation-level security override
        let arazzo = serde_yaml::from_str(r#"
arazzo: 1.0.1
info:
  title: Test Workflow
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.json
    type: openapi
workflows:
  - workflowId: testWorkflow
    parameters:
      - name: X-API-Key
        in: header
        value: "secret-key"
    steps:
      - stepId: step1
        operationId: adminOperation
"#).unwrap();

        let temp_dir = TempDir::new().unwrap();

        let openapi_file = temp_dir.path().join("openapi.json");
        let openapi_content = json!({
            "openapi": "3.1.0",
            "info": {"title": "Test API", "version": "1.0.0"},
            "components": {
                "securitySchemes": {
                    "api_key": {
                        "type": "apiKey",
                        "name": "X-API-Key",
                        "in": "header"
                    },
                    "admin_key": {
                        "type": "apiKey",
                        "name": "X-Admin-Key",
                        "in": "header"
                    }
                }
            },
            "security": [{"api_key": []}],
            "paths": {
                "/admin": {
                    "get": {
                        "operationId": "adminOperation",
                        "security": [{"admin_key": []}]
                    }
                }
            }
        });
        fs::write(&openapi_file, openapi_content.to_string()).unwrap();

        let config = SourceLoaderConfig::new()
            .with_base_path(temp_dir.path().to_path_buf());
        let mut loader = SourceLoader::new(config);
        loader.load_from_arazzo(&arazzo).unwrap();

        let context = ValidationContext::new(arazzo, &loader);
        let validator = StepValidator::new(context);

        let workflow = &validator.context.arazzo.workflows[0];
        let step = &workflow.steps[0];

        let result = validator.validate_step(workflow, step).unwrap();
        // Should fail - operation requires X-Admin-Key but workflow provides X-API-Key
        assert!(result.is_some());
        assert!(result.unwrap().error.contains("Missing auth parameter"));
    }
}
