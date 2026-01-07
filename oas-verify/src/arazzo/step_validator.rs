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
                self.validate_parameters(workflow, step, operation, params)?;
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
                self.validate_parameters(workflow, step, op, params)?;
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
    fn validate_parameters(
        &self,
        workflow: &Workflow,
        step: &Step,
        operation: &Value,
        step_params: &[Parameter],
    ) -> StepValidationResult<Option<StepValidationIssue>> {
        if let Some(op_params) = operation.get("parameters") {
            if let Some(params_array) = op_params.as_array() {
                // Build a map of operation parameters by name and location
                let mut op_param_map: HashMap<(String, String), &Value> = HashMap::new();

                for param in params_array {
                    if let Some(name) = param.get("name").and_then(|v| v.as_str()) {
                        if let Some(loc) = param.get("in").and_then(|v| v.as_str()) {
                            op_param_map.insert((name.to_string(), loc.to_string()), param);
                        }
                    }
                }

                // Check each step parameter
                for step_param in step_params {
                    let location_str = format!("{:?}", step_param.location);
                    let key = (step_param.name.clone(), location_str.clone());

                    if !op_param_map.contains_key(&key) {
                        return Ok(Some(StepValidationIssue {
                            step_id: step.step_id.clone(),
                            workflow_id: workflow.workflow_id.clone(),
                            error: StepValidationError::ParameterMismatch {
                                step_id: step.step_id.clone(),
                                param_name: step_param.name.clone(),
                                location: location_str,
                                operation: format!("{:?}", step.operation_target),
                            }.to_string(),
                        }));
                    }

                    // Check if parameter is required but not provided
                    if let Some(op_param) = op_param_map.get(&key) {
                        if let Some(required) = op_param.get("required").and_then(|v| v.as_bool()) {
                            if required && step_param.value.is_empty() {
                                return Ok(Some(StepValidationIssue {
                                    step_id: step.step_id.clone(),
                                    workflow_id: workflow.workflow_id.clone(),
                                    error: StepValidationError::MissingRequiredParameter {
                                        step_id: step.step_id.clone(),
                                        param_name: step_param.name.clone(),
                                        location: location_str,
                                    }.to_string(),
                                }));
                            }
                        }
                    }
                }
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
}
