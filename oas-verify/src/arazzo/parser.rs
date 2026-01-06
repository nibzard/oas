//! Arazzo 1.0.1 parser - load and validate workflow descriptions
//!
//! This module provides functionality to parse Arazzo workflow descriptions
//! from YAML or JSON files and generate summaries.

use super::types::ArazzoDescription;
use std::path::Path;
use thiserror::Error;
use serde::{Serialize, Deserialize};

/// Error type for Arazzo parsing
#[derive(Debug, Error)]
pub enum ArazzoParseError {
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("YAML parsing error: {0}")]
    YamlError(String),

    #[error("JSON parsing error: {0}")]
    JsonError(String),

    #[error("Invalid Arazzo version: {0}")]
    InvalidVersion(String),

    #[error("Missing required field: {0}")]
    MissingField(String),

    #[error("Validation error: {0}")]
    ValidationError(String),
}

/// Result type for Arazzo parsing
pub type ArazzoParseResult<T> = Result<T, ArazzoParseError>;

/// Load and parse an Arazzo workflow description from a file
///
/// Supports both YAML (.yaml, .yml) and JSON (.json) formats.
pub fn load_arazzo_file(path: &Path) -> ArazzoParseResult<ArazzoDescription> {
    let content = std::fs::read_to_string(path)?;

    // Detect format from extension
    let extension = path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase());

    let desc = match extension.as_deref() {
        Some("yaml") | Some("yml") => parse_arazzo_yaml(&content)?,
        Some("json") => parse_arazzo_json(&content)?,
        _ => {
            // Try YAML first, then JSON
            match parse_arazzo_yaml(&content) {
                Ok(desc) => desc,
                Err(_) => parse_arazzo_json(&content)?,
            }
        }
    };

    // Validate the description
    validate_arazzo(&desc)?;

    Ok(desc)
}

/// Parse an Arazzo description from YAML string
pub fn parse_arazzo_yaml(yaml_str: &str) -> ArazzoParseResult<ArazzoDescription> {
    serde_yaml::from_str(yaml_str)
        .map_err(|e| ArazzoParseError::YamlError(format!("{}", e)))
}

/// Parse an Arazzo description from JSON string
pub fn parse_arazzo_json(json_str: &str) -> ArazzoParseResult<ArazzoDescription> {
    serde_json::from_str(json_str)
        .map_err(|e| ArazzoParseError::JsonError(format!("{}", e)))
}

/// Validate an Arazzo description
///
/// Checks that required fields are present and the version is supported.
fn validate_arazzo(desc: &ArazzoDescription) -> ArazzoParseResult<()> {
    // Check arazzo version
    if !desc.arazzo.starts_with("1.0") {
        return Err(ArazzoParseError::InvalidVersion(desc.arazzo.clone()));
    }

    // Check required fields in info
    if desc.info.title.is_empty() {
        return Err(ArazzoParseError::MissingField("info.title".to_string()));
    }
    if desc.info.version.is_empty() {
        return Err(ArazzoParseError::MissingField("info.version".to_string()));
    }

    // Check source descriptions
    if desc.source_descriptions.is_empty() {
        return Err(ArazzoParseError::ValidationError(
            "At least one source description is required".to_string()
        ));
    }

    // Check workflows
    if desc.workflows.is_empty() {
        return Err(ArazzoParseError::ValidationError(
            "At least one workflow is required".to_string()
        ));
    }

    // Validate each workflow
    for workflow in &desc.workflows {
        validate_workflow(workflow)?;
    }

    // Check for circular dependencies between workflows
    validate_workflow_dependencies(&desc.workflows)?;

    Ok(())
}

/// Validate a workflow
fn validate_workflow(workflow: &super::types::Workflow) -> ArazzoParseResult<()> {
    if workflow.workflow_id.is_empty() {
        return Err(ArazzoParseError::MissingField("workflow.workflowId".to_string()));
    }

    if workflow.steps.is_empty() {
        return Err(ArazzoParseError::ValidationError(
            format!("Workflow '{}' must have at least one step", workflow.workflow_id)
        ));
    }

    // Check for duplicate step IDs
    let mut seen_step_ids = std::collections::HashSet::new();
    for step in &workflow.steps {
        if step.step_id.is_empty() {
            return Err(ArazzoParseError::ValidationError(
                format!("Workflow '{}' contains a step with empty stepId", workflow.workflow_id)
            ));
        }
        if !seen_step_ids.insert(&step.step_id) {
            return Err(ArazzoParseError::ValidationError(
                format!("Workflow '{}' contains duplicate stepId: '{}'", workflow.workflow_id, step.step_id)
            ));
        }
    }

    Ok(())
}

/// Validate workflow dependencies for cycles
///
/// Uses depth-first search to detect circular dependencies between workflows.
/// A circular dependency occurs when workflow A depends on B, B depends on C,
/// and C depends on A (directly or transitively).
fn validate_workflow_dependencies(workflows: &[super::types::Workflow]) -> ArazzoParseResult<()> {
    use std::collections::{HashMap, HashSet};

    // Build adjacency map: workflow_id -> dependencies
    let mut dep_map: HashMap<String, Vec<String>> = HashMap::new();
    let mut workflow_ids: HashSet<String> = HashSet::new();

    for wf in workflows {
        workflow_ids.insert(wf.workflow_id.clone());
        let deps = wf.depends_on.clone().unwrap_or_default();
        if !deps.is_empty() {
            dep_map.insert(wf.workflow_id.clone(), deps);
        }
    }

    // Verify all dependencies reference valid workflows
    for (wf_id, deps) in &dep_map {
        for dep in deps {
            if !workflow_ids.contains(dep) {
                return Err(ArazzoParseError::ValidationError(
                    format!("Workflow '{}' depends on non-existent workflow '{}'", wf_id, dep)
                ));
            }
        }
    }

    // Detect cycles using DFS
    let mut visiting = HashSet::new();
    let mut visited = HashSet::new();

    for wf_id in &workflow_ids {
        if !visited.contains(wf_id) {
            if let Some(cycle) = detect_cycle_dfs(wf_id, &dep_map, &mut visiting, &mut visited) {
                return Err(ArazzoParseError::ValidationError(
                    format!("Circular dependency detected in workflows: {}", cycle.join(" -> "))
                ));
            }
        }
    }

    Ok(())
}

/// Depth-first search to detect cycles in dependency graph
///
/// Returns the cycle path if one is found, None otherwise.
fn detect_cycle_dfs(
    node: &str,
    dep_map: &std::collections::HashMap<String, Vec<String>>,
    visiting: &mut std::collections::HashSet<String>,
    visited: &mut std::collections::HashSet<String>,
) -> Option<Vec<String>> {
    if visited.contains(node) {
        return None;
    }

    if visiting.contains(node) {
        // Found a cycle
        return Some(vec![node.to_string()]);
    }

    visiting.insert(node.to_string());

    if let Some(deps) = dep_map.get(node) {
        for dep in deps {
            if let Some(mut cycle) = detect_cycle_dfs(dep, dep_map, visiting, visited) {
                cycle.push(node.to_string());
                // Check if we've completed the cycle back to the start
                if cycle.first() == cycle.last() {
                    return Some(cycle);
                }
                // Otherwise continue building the path
                if cycle.len() > 1 && cycle.first() == Some(&dep.to_string()) {
                    return Some(cycle);
                }
            }
        }
    }

    visiting.remove(node);
    visited.insert(node.to_string());

    None
}

/// Summary information about an Arazzo workflow description
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArazzoSummary {
    /// Arazzo specification version
    pub arazzo_version: String,
    /// Info title
    pub title: String,
    /// Info version
    pub version: String,
    /// Number of source descriptions
    pub source_count: usize,
    /// Number of workflows
    pub workflow_count: usize,
    /// Workflow details
    pub workflows: Vec<WorkflowSummary>,
}

/// Summary of a single workflow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowSummary {
    /// Workflow ID
    pub workflow_id: String,
    /// Summary text
    pub summary: Option<String>,
    /// Number of steps
    pub step_count: usize,
    /// Workflow dependencies
    pub depends_on: Vec<String>,
    /// Step details
    pub steps: Vec<StepSummary>,
}

/// Summary of a single step
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepSummary {
    /// Step ID
    pub step_id: String,
    /// Step description
    pub description: Option<String>,
    /// Operation target (operationId, operationPath, or workflowId)
    pub operation_target: String,
    /// Number of parameters
    pub parameter_count: usize,
    /// Has request body
    pub has_request_body: bool,
    /// Has success criteria
    pub has_success_criteria: bool,
    /// Has success actions
    pub has_success_actions: bool,
    /// Has failure actions
    pub has_failure_actions: bool,
}

/// Generate a summary of an Arazzo description
pub fn summarize_arazzo(desc: &ArazzoDescription) -> ArazzoSummary {
    let workflows: Vec<WorkflowSummary> = desc.workflows
        .iter()
        .map(summarize_workflow)
        .collect();

    ArazzoSummary {
        arazzo_version: desc.arazzo.clone(),
        title: desc.info.title.clone(),
        version: desc.info.version.clone(),
        source_count: desc.source_descriptions.len(),
        workflow_count: desc.workflows.len(),
        workflows,
    }
}

/// Generate a summary of a workflow
fn summarize_workflow(workflow: &super::types::Workflow) -> WorkflowSummary {
    let steps: Vec<StepSummary> = workflow.steps
        .iter()
        .map(summarize_step)
        .collect();

    WorkflowSummary {
        workflow_id: workflow.workflow_id.clone(),
        summary: workflow.summary.clone(),
        step_count: workflow.steps.len(),
        depends_on: workflow.depends_on.clone().unwrap_or_default(),
        steps,
    }
}

/// Generate a summary of a step
fn summarize_step(step: &super::types::Step) -> StepSummary {
    use super::types::OperationTarget;

    let operation_target = match &step.operation_target {
        OperationTarget::OperationId { operation_id } => {
            format!("operationId: {}", operation_id)
        }
        OperationTarget::OperationPath { operation_path } => {
            format!("operationPath: {}", operation_path)
        }
        OperationTarget::WorkflowId { workflow_id } => {
            format!("workflowId: {}", workflow_id)
        }
    };

    StepSummary {
        step_id: step.step_id.clone(),
        description: step.description.clone(),
        operation_target,
        parameter_count: step.parameters.as_ref().map(|p| p.len()).unwrap_or(0),
        has_request_body: step.request_body.is_some(),
        has_success_criteria: step.success_criteria.is_some()
            && step.success_criteria.as_ref().map(|c| !c.is_empty()).unwrap_or(false),
        has_success_actions: step.on_success.is_some()
            && step.on_success.as_ref().map(|a| !a.is_empty()).unwrap_or(false),
        has_failure_actions: step.on_failure.is_some()
            && step.on_failure.as_ref().map(|a| !a.is_empty()).unwrap_or(false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_arazzo_yaml_minimal() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test Workflow
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: https://api.example.com/openapi.yaml
    type: openapi
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: testOperation
"#;

        let result = parse_arazzo_yaml(yaml);
        assert!(result.is_ok());

        let desc = result.unwrap();
        assert_eq!(desc.arazzo, "1.0.1");
        assert_eq!(desc.info.title, "Test Workflow");
        assert_eq!(desc.workflows.len(), 1);
    }

    #[test]
    fn test_parse_arazzo_json_minimal() {
        let json = r#"{
  "arazzo": "1.0.1",
  "info": {
    "title": "Test Workflow",
    "version": "1.0.0"
  },
  "sourceDescriptions": [
    {
      "name": "test-api",
      "url": "https://api.example.com/openapi.yaml",
      "type": "openapi"
    }
  ],
  "workflows": [
    {
      "workflowId": "testWorkflow",
      "steps": [
        {
          "stepId": "step1",
          "operationId": "testOperation"
        }
      ]
    }
  ]
}"#;

        let result = parse_arazzo_json(json);
        assert!(result.is_ok());

        let desc = result.unwrap();
        assert_eq!(desc.arazzo, "1.0.1");
        assert_eq!(desc.info.title, "Test Workflow");
    }

    #[test]
    fn test_validate_arazzo_missing_title() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: ""
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: test
    steps:
      - stepId: step1
        operationId: op
"#;

        let desc = parse_arazzo_yaml(yaml).unwrap();
        let result = validate_arazzo(&desc);
        assert!(result.is_err());
    }

    #[test]
    fn test_validate_arazzo_invalid_version() {
        let yaml = r#"
arazzo: 2.0.0
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: test
    steps:
      - stepId: step1
        operationId: op
"#;

        let desc = parse_arazzo_yaml(yaml).unwrap();
        let result = validate_arazzo(&desc);
        assert!(result.is_err());
    }

    #[test]
    fn test_summarize_arazzo() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Pet Store Workflow
  version: 1.0.0
  summary: Example workflow
sourceDescriptions:
  - name: petstore-api
    url: openapi.yaml
    type: openapi
  - name: auth-api
    url: auth.yaml
    type: openapi
workflows:
  - workflowId: createPet
    summary: Create a new pet
    dependsOn:
      - authenticate
    steps:
      - stepId: step1
        description: Get pet details
        operationId: getPets
        parameters:
          - name: limit
            in: query
            value: "10"
      - stepId: step2
        operationId: createPet
        requestBody:
          contentType: application/json
          payload:
            name: Fluffy
        successCriteria:
          - condition: "$statusCode == 201"
  - workflowId: authenticate
    steps:
      - stepId: authStep
        workflowId: nestedAuth
"#;

        let desc = parse_arazzo_yaml(yaml).unwrap();
        let summary = summarize_arazzo(&desc);

        assert_eq!(summary.arazzo_version, "1.0.1");
        assert_eq!(summary.title, "Pet Store Workflow");
        assert_eq!(summary.source_count, 2);
        assert_eq!(summary.workflow_count, 2);

        // Check first workflow
        let wf1 = &summary.workflows[0];
        assert_eq!(wf1.workflow_id, "createPet");
        assert_eq!(wf1.summary, Some("Create a new pet".to_string()));
        assert_eq!(wf1.step_count, 2);
        assert_eq!(wf1.depends_on, vec!["authenticate"]);
        assert_eq!(wf1.steps[0].parameter_count, 1);
        assert!(!wf1.steps[0].has_request_body);
        assert!(wf1.steps[1].has_request_body);
        assert!(wf1.steps[1].has_success_criteria);

        // Check second workflow
        let wf2 = &summary.workflows[1];
        assert_eq!(wf2.workflow_id, "authenticate");
        assert_eq!(wf2.step_count, 1);
        assert!(wf2.depends_on.is_empty());
    }

    #[test]
    fn test_validate_duplicate_step_ids() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: op1
      - stepId: step1
        operationId: op2
"#;

        let desc = parse_arazzo_yaml(yaml).unwrap();
        let result = validate_arazzo(&desc);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("duplicate stepId"));
        assert!(err.to_string().contains("step1"));
    }

    #[test]
    fn test_validate_circular_workflow_dependencies() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: workflowA
    dependsOn:
      - workflowB
    steps:
      - stepId: step1
        operationId: op1
  - workflowId: workflowB
    dependsOn:
      - workflowC
    steps:
      - stepId: step1
        operationId: op2
  - workflowId: workflowC
    dependsOn:
      - workflowA
    steps:
      - stepId: step1
        operationId: op3
"#;

        let desc = parse_arazzo_yaml(yaml).unwrap();
        let result = validate_arazzo(&desc);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("Circular dependency"));
    }

    #[test]
    fn test_validate_invalid_workflow_dependency() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: workflowA
    dependsOn:
      - nonexistentWorkflow
    steps:
      - stepId: step1
        operationId: op1
  - workflowId: workflowB
    steps:
      - stepId: step1
        operationId: op2
"#;

        let desc = parse_arazzo_yaml(yaml).unwrap();
        let result = validate_arazzo(&desc);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("non-existent workflow"));
    }

    #[test]
    fn test_validate_valid_workflow_dependencies() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: workflowA
    dependsOn:
      - workflowB
      - workflowC
    steps:
      - stepId: step1
        operationId: op1
  - workflowId: workflowB
    steps:
      - stepId: step1
        operationId: op2
  - workflowId: workflowC
    dependsOn:
      - workflowB
    steps:
      - stepId: step1
        operationId: op3
"#;

        let desc = parse_arazzo_yaml(yaml).unwrap();
        let result = validate_arazzo(&desc);
        assert!(result.is_ok(), "Should validate valid DAG dependencies");
    }

    #[test]
    fn test_validate_direct_circular_workflow_dependency() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: test-api
    url: openapi.yaml
workflows:
  - workflowId: workflowA
    dependsOn:
      - workflowB
    steps:
      - stepId: step1
        operationId: op1
  - workflowId: workflowB
    dependsOn:
      - workflowA
    steps:
      - stepId: step1
        operationId: op2
"#;

        let desc = parse_arazzo_yaml(yaml).unwrap();
        let result = validate_arazzo(&desc);
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("Circular dependency"));
    }
}
