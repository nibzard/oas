//! Normalized Arazzo representation with indices and dependency graph
//!
//! This module provides the normalized representation of Arazzo documents
//! with computed indices for efficient lookups and a dependency graph
//! for workflow validation.

use std::collections::HashMap;
use super::types::*;

/// Arazzo version enumeration
///
/// Represents supported versions of the Arazzo specification.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ArazzoVersion {
    /// Arazzo 1.0.0
    V1_0_0,
    /// Arazzo 1.0.1 (current stable)
    V1_0_1,
}

impl ArazzoVersion {
    /// Parse version string to ArazzoVersion
    pub fn from_str(version: &str) -> Option<ArazzoVersion> {
        match version {
            "1.0.0" => Some(ArazzoVersion::V1_0_0),
            "1.0.1" => Some(ArazzoVersion::V1_0_1),
            _ => None,
        }
    }

    /// Get version as string
    pub fn as_str(&self) -> &'static str {
        match self {
            ArazzoVersion::V1_0_0 => "1.0.0",
            ArazzoVersion::V1_0_1 => "1.0.1",
        }
    }
}

/// Normalized Arazzo description with resolved metadata
///
/// Provides an enhanced view of the Arazzo document with computed
/// indices for efficient validation and lookup operations.
#[derive(Debug, Clone)]
pub struct NormalizedArazzo {
    /// Raw parsed Arazzo description
    pub raw: ArazzoDescription,
    /// Source location (file path or URL)
    pub source_location: String,
    /// Parsed Arazzo version
    pub version: ArazzoVersion,
    /// Index mapping workflowId -> workflow index
    pub workflow_index: HashMap<String, usize>,
    /// Index mapping source name -> source index
    pub source_index: HashMap<String, usize>,
    /// Workflow dependency graph
    pub dependency_graph: DependencyGraph,
    /// Index mapping stepId -> (workflow_index, step_index)
    pub step_index: HashMap<String, (usize, usize)>,
}

impl NormalizedArazzo {
    /// Create a normalized Arazzo description
    ///
    /// Builds indices and the dependency graph from the raw description.
    pub fn new(
        raw: ArazzoDescription,
        source_location: String,
    ) -> Result<NormalizedArazzo, NormalizationError> {
        // Parse version
        let version = ArazzoVersion::from_str(&raw.arazzo)
            .ok_or_else(|| NormalizationError::UnsupportedVersion {
                version: raw.arazzo.clone(),
            })?;

        // Build workflow index
        let mut workflow_index = HashMap::new();
        for (idx, workflow) in raw.workflows.iter().enumerate() {
            if workflow_index.contains_key(&workflow.workflow_id) {
                return Err(NormalizationError::DuplicateWorkflowId {
                    workflow_id: workflow.workflow_id.clone(),
                });
            }
            workflow_index.insert(workflow.workflow_id.clone(), idx);
        }

        // Build source index
        let mut source_index = HashMap::new();
        for (idx, source) in raw.source_descriptions.iter().enumerate() {
            if source_index.contains_key(&source.name) {
                return Err(NormalizationError::DuplicateSourceName {
                    source_name: source.name.clone(),
                });
            }
            source_index.insert(source.name.clone(), idx);
        }

        // Build step index
        let mut step_index = HashMap::new();
        for (workflow_idx, workflow) in raw.workflows.iter().enumerate() {
            for (step_idx, step) in workflow.steps.iter().enumerate() {
                if step_index.contains_key(&step.step_id) {
                    return Err(NormalizationError::DuplicateStepId {
                        step_id: step.step_id.clone(),
                    });
                }
                step_index.insert(step.step_id.clone(), (workflow_idx, step_idx));
            }
        }

        // Build dependency graph
        let dependency_graph = DependencyGraph::build(&raw)?;

        Ok(NormalizedArazzo {
            raw,
            source_location,
            version,
            workflow_index,
            source_index,
            dependency_graph,
            step_index,
        })
    }

    /// Get workflow by ID
    pub fn get_workflow(&self, workflow_id: &str) -> Option<&Workflow> {
        self.workflow_index
            .get(workflow_id)
            .and_then(|&idx| self.raw.workflows.get(idx))
    }

    /// Get source description by name
    pub fn get_source(&self, source_name: &str) -> Option<&SourceDescription> {
        self.source_index
            .get(source_name)
            .and_then(|&idx| self.raw.source_descriptions.get(idx))
    }

    /// Get step by ID
    pub fn get_step(&self, step_id: &str) -> Option<(&Workflow, &Step)> {
        self.step_index.get(step_id).and_then(|&(workflow_idx, step_idx)| {
            self.raw
                .workflows
                .get(workflow_idx)
                .and_then(|workflow| workflow.steps.get(step_idx).map(|step| (workflow, step)))
        })
    }

    /// Check if workflow dependencies are satisfied
    pub fn check_dependencies(&self, workflow_id: &str) -> Result<(), DependencyError> {
        let workflow = self
            .get_workflow(workflow_id)
            .ok_or_else(|| DependencyError::WorkflowNotFound {
                workflow_id: workflow_id.to_string(),
            })?;

        if let Some(deps) = &workflow.depends_on {
            for dep_id in deps {
                if !self.workflow_index.contains_key(dep_id) {
                    return Err(DependencyError::MissingDependency {
                        workflow_id: workflow_id.to_string(),
                        dependency: dep_id.clone(),
                    });
                }
            }
        }

        Ok(())
    }

    /// Get topological order of workflows
    ///
    /// Returns workflows in dependency order (dependencies before dependents).
    pub fn topological_order(&self) -> Result<Vec<String>, DependencyError> {
        self.dependency_graph.topological_sort()
    }
}

/// Workflow dependency graph
///
/// Represents dependencies between workflows as a directed graph.
#[derive(Debug, Clone)]
pub struct DependencyGraph {
    /// Graph nodes (workflows)
    pub nodes: Vec<WorkflowNode>,
    /// Graph edges (dependencies)
    pub edges: Vec<DependencyEdge>,
}

impl DependencyGraph {
    /// Build dependency graph from Arazzo description
    pub fn build(arazzo: &ArazzoDescription) -> Result<DependencyGraph, NormalizationError> {
        let mut nodes = Vec::new();
        let mut edges = Vec::new();

        // Create nodes
        for workflow in &arazzo.workflows {
            let dependencies = workflow.depends_on.clone().unwrap_or_default();
            nodes.push(WorkflowNode {
                workflow_id: workflow.workflow_id.clone(),
                dependencies,
            });
        }

        // Create edges
        for node in &nodes {
            for dep_id in &node.dependencies {
                edges.push(DependencyEdge {
                    from: dep_id.clone(),
                    to: node.workflow_id.clone(),
                });
            }
        }

        Ok(DependencyGraph { nodes, edges })
    }

    /// Detect cycles in the dependency graph
    ///
    /// Returns a vector of cycle paths if any cycles are detected.
    pub fn detect_cycles(&self) -> Vec<Vec<String>> {
        let mut cycles = Vec::new();
        let mut visited = std::collections::HashSet::new();
        let mut rec_stack = std::collections::HashSet::new();
        let mut path = Vec::new();

        for node in &self.nodes {
            if !visited.contains(&node.workflow_id) {
                if let Some(cycle) = self.dfs_detect_cycles(
                    &node.workflow_id,
                    &mut visited,
                    &mut rec_stack,
                    &mut path,
                ) {
                    cycles.push(cycle);
                }
            }
        }

        cycles
    }

    /// Depth-first search to detect cycles
    fn dfs_detect_cycles(
        &self,
        workflow_id: &str,
        visited: &mut std::collections::HashSet<String>,
        rec_stack: &mut std::collections::HashSet<String>,
        path: &mut Vec<String>,
    ) -> Option<Vec<String>> {
        visited.insert(workflow_id.to_string());
        rec_stack.insert(workflow_id.to_string());
        path.push(workflow_id.to_string());

        // Find dependencies of this workflow
        if let Some(node) = self.find_node(workflow_id) {
            for dep_id in &node.dependencies {
                if !visited.contains(dep_id) {
                    if let Some(cycle) =
                        self.dfs_detect_cycles(dep_id, visited, rec_stack, path)
                    {
                        return Some(cycle);
                    }
                } else if rec_stack.contains(dep_id) {
                    // Found a cycle
                    let cycle_start = path.iter().position(|id| id == dep_id).unwrap();
                    return Some(path[cycle_start..].to_vec());
                }
            }
        }

        path.pop();
        rec_stack.remove(workflow_id);
        None
    }

    /// Find node by workflow ID
    fn find_node(&self, workflow_id: &str) -> Option<&WorkflowNode> {
        self.nodes.iter().find(|n| n.workflow_id == workflow_id)
    }

    /// Topological sort of workflows
    ///
    /// Returns workflows in dependency order. Returns error if cycle detected.
    pub fn topological_sort(&self) -> Result<Vec<String>, DependencyError> {
        // Check for cycles first
        let cycles = self.detect_cycles();
        if !cycles.is_empty() {
            return Err(DependencyError::CycleDetected {
                cycle: cycles[0].clone(),
            });
        }

        let mut sorted = Vec::new();
        let mut visited = std::collections::HashSet::new();

        for node in &self.nodes {
            if !visited.contains(&node.workflow_id) {
                self.topological_visit(&node.workflow_id, &mut visited, &mut sorted);
            }
        }

        Ok(sorted)
    }

    /// Visit node for topological sort
    fn topological_visit(
        &self,
        workflow_id: &str,
        visited: &mut std::collections::HashSet<String>,
        sorted: &mut Vec<String>,
    ) {
        visited.insert(workflow_id.to_string());

        if let Some(node) = self.find_node(workflow_id) {
            for dep_id in &node.dependencies {
                if !visited.contains(dep_id) {
                    self.topological_visit(dep_id, visited, sorted);
                }
            }
        }

        sorted.push(workflow_id.to_string());
    }
}

/// Workflow node in dependency graph
#[derive(Debug, Clone)]
pub struct WorkflowNode {
    /// Workflow identifier
    pub workflow_id: String,
    /// List of workflow IDs this workflow depends on
    pub dependencies: Vec<String>,
}

/// Dependency edge in graph
#[derive(Debug, Clone)]
pub struct DependencyEdge {
    /// Source workflow ID (dependency)
    pub from: String,
    /// Target workflow ID (dependent)
    pub to: String,
}

/// Normalization error
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NormalizationError {
    /// Unsupported Arazzo version
    UnsupportedVersion { version: String },
    /// Duplicate workflow ID
    DuplicateWorkflowId { workflow_id: String },
    /// Duplicate source name
    DuplicateSourceName { source_name: String },
    /// Duplicate step ID
    DuplicateStepId { step_id: String },
}

impl std::fmt::Display for NormalizationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NormalizationError::UnsupportedVersion { version } => {
                write!(f, "Unsupported Arazzo version: {}", version)
            }
            NormalizationError::DuplicateWorkflowId { workflow_id } => {
                write!(f, "Duplicate workflow ID: {}", workflow_id)
            }
            NormalizationError::DuplicateSourceName { source_name } => {
                write!(f, "Duplicate source name: {}", source_name)
            }
            NormalizationError::DuplicateStepId { step_id } => {
                write!(f, "Duplicate step ID: {}", step_id)
            }
        }
    }
}

impl std::error::Error for NormalizationError {}

/// Dependency validation error
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DependencyError {
    /// Workflow not found
    WorkflowNotFound { workflow_id: String },
    /// Missing dependency
    MissingDependency {
        workflow_id: String,
        dependency: String,
    },
    /// Cycle detected in dependencies
    CycleDetected { cycle: Vec<String> },
}

impl std::fmt::Display for DependencyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DependencyError::WorkflowNotFound { workflow_id } => {
                write!(f, "Workflow not found: {}", workflow_id)
            }
            DependencyError::MissingDependency {
                workflow_id,
                dependency,
            } => {
                write!(
                    f,
                    "Workflow '{}' depends on non-existent workflow '{}'",
                    workflow_id, dependency
                )
            }
            DependencyError::CycleDetected { cycle } => {
                write!(f, "Cycle detected in workflow dependencies: {:?}", cycle)
            }
        }
    }
}

impl std::error::Error for DependencyError {}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_yaml;

    #[test]
    fn test_arazzo_version() {
        assert_eq!(
            ArazzoVersion::from_str("1.0.0"),
            Some(ArazzoVersion::V1_0_0)
        );
        assert_eq!(
            ArazzoVersion::from_str("1.0.1"),
            Some(ArazzoVersion::V1_0_1)
        );
        assert_eq!(ArazzoVersion::from_str("2.0.0"), None);

        assert_eq!(ArazzoVersion::V1_0_0.as_str(), "1.0.0");
        assert_eq!(ArazzoVersion::V1_0_1.as_str(), "1.0.1");
    }

    #[test]
    fn test_normalize_simple_arazzo() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi.yaml
workflows:
  - workflowId: test
    steps:
      - stepId: step1
        operationId: testOp
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let normalized = NormalizedArazzo::new(raw, "test.yaml".to_string()).unwrap();

        assert_eq!(normalized.version, ArazzoVersion::V1_0_1);
        assert_eq!(normalized.workflow_index.len(), 1);
        assert_eq!(normalized.source_index.len(), 1);
        assert!(normalized.workflow_index.contains_key("test"));
        assert!(normalized.source_index.contains_key("api"));
    }

    #[test]
    fn test_normalize_duplicate_workflow_id() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi.yaml
workflows:
  - workflowId: duplicate
    steps:
      - stepId: step1
        operationId: testOp
  - workflowId: duplicate
    steps:
      - stepId: step2
        operationId: testOp2
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let result = NormalizedArazzo::new(raw, "test.yaml".to_string());
        assert!(matches!(
            result.err(),
            Some(NormalizationError::DuplicateWorkflowId { .. })
        ));
    }

    #[test]
    fn test_normalize_duplicate_source_name() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi1.yaml
  - name: api
    url: openapi2.yaml
workflows:
  - workflowId: test
    steps:
      - stepId: step1
        operationId: testOp
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let result = NormalizedArazzo::new(raw, "test.yaml".to_string());
        assert!(matches!(
            result.err(),
            Some(NormalizationError::DuplicateSourceName { .. })
        ));
    }

    #[test]
    fn test_dependency_graph_build() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi.yaml
workflows:
  - workflowId: workflow1
    steps:
      - stepId: step1
        operationId: testOp
  - workflowId: workflow2
    dependsOn:
      - workflow1
    steps:
      - stepId: step2
        operationId: testOp
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let normalized = NormalizedArazzo::new(raw, "test.yaml".to_string()).unwrap();

        assert_eq!(normalized.dependency_graph.nodes.len(), 2);
        assert_eq!(normalized.dependency_graph.edges.len(), 1);
        assert_eq!(
            normalized.dependency_graph.edges[0].from,
            "workflow1"
        );
        assert_eq!(
            normalized.dependency_graph.edges[0].to,
            "workflow2"
        );
    }

    #[test]
    fn test_dependency_graph_cycle_detection() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi.yaml
workflows:
  - workflowId: workflow1
    dependsOn:
      - workflow2
    steps:
      - stepId: step1
        operationId: testOp
  - workflowId: workflow2
    dependsOn:
      - workflow1
    steps:
      - stepId: step2
        operationId: testOp
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let normalized = NormalizedArazzo::new(raw, "test.yaml".to_string()).unwrap();

        let cycles = normalized.dependency_graph.detect_cycles();
        assert_eq!(cycles.len(), 1);
        assert!(cycles[0].contains(&"workflow1".to_string()));
        assert!(cycles[0].contains(&"workflow2".to_string()));
    }

    #[test]
    fn test_topological_sort() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi.yaml
workflows:
  - workflowId: workflow1
    steps:
      - stepId: step1
        operationId: testOp
  - workflowId: workflow2
    dependsOn:
      - workflow1
    steps:
      - stepId: step2
        operationId: testOp
  - workflowId: workflow3
    dependsOn:
      - workflow2
    steps:
      - stepId: step3
        operationId: testOp
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let normalized = NormalizedArazzo::new(raw, "test.yaml".to_string()).unwrap();

        let sorted = normalized.topological_order().unwrap();
        let pos1 = sorted.iter().position(|id| id == "workflow1").unwrap();
        let pos2 = sorted.iter().position(|id| id == "workflow2").unwrap();
        let pos3 = sorted.iter().position(|id| id == "workflow3").unwrap();

        assert!(pos1 < pos2); // workflow1 before workflow2
        assert!(pos2 < pos3); // workflow2 before workflow3
    }

    #[test]
    fn test_topological_sort_with_cycle() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi.yaml
workflows:
  - workflowId: workflow1
    dependsOn:
      - workflow2
    steps:
      - stepId: step1
        operationId: testOp
  - workflowId: workflow2
    dependsOn:
      - workflow1
    steps:
      - stepId: step2
        operationId: testOp
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let normalized = NormalizedArazzo::new(raw, "test.yaml".to_string()).unwrap();

        let result = normalized.topological_order();
        assert!(matches!(
            result.err(),
            Some(DependencyError::CycleDetected { .. })
        ));
    }

    #[test]
    fn test_get_workflow() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi.yaml
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: testOp
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let normalized = NormalizedArazzo::new(raw, "test.yaml".to_string()).unwrap();

        let workflow = normalized.get_workflow("testWorkflow");
        assert!(workflow.is_some());
        assert_eq!(workflow.unwrap().workflow_id, "testWorkflow");

        let missing = normalized.get_workflow("missing");
        assert!(missing.is_none());
    }

    #[test]
    fn test_get_source() {
        let yaml = r#"
arazzo: 1.0.1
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
        operationId: testOp
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let normalized = NormalizedArazzo::new(raw, "test.yaml".to_string()).unwrap();

        let source = normalized.get_source("test-api");
        assert!(source.is_some());
        assert_eq!(source.unwrap().name, "test-api");
    }

    #[test]
    fn test_get_step() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi.yaml
workflows:
  - workflowId: testWorkflow
    steps:
      - stepId: step1
        operationId: testOp
      - stepId: step2
        operationId: testOp2
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let normalized = NormalizedArazzo::new(raw, "test.yaml".to_string()).unwrap();

        let step = normalized.get_step("step1");
        assert!(step.is_some());
        assert_eq!(step.unwrap().1.step_id, "step1");
    }

    #[test]
    fn test_check_dependencies() {
        let yaml = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi.yaml
workflows:
  - workflowId: workflow1
    steps:
      - stepId: step1
        operationId: testOp
  - workflowId: workflow2
    dependsOn:
      - workflow1
    steps:
      - stepId: step2
        operationId: testOp
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let normalized = NormalizedArazzo::new(raw, "test.yaml".to_string()).unwrap();

        // Valid dependency
        assert!(normalized.check_dependencies("workflow2").is_ok());

        // Missing dependency
        let result = normalized.check_dependencies("workflow1");
        assert!(result.is_ok()); // workflow1 has no dependencies

        // Invalid dependency
        let yaml_invalid = r#"
arazzo: 1.0.1
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi.yaml
workflows:
  - workflowId: workflow1
    dependsOn:
      - nonexistent
    steps:
      - stepId: step1
        operationId: testOp
"#;
        let raw_invalid: ArazzoDescription = serde_yaml::from_str(yaml_invalid).unwrap();
        let normalized_invalid =
            NormalizedArazzo::new(raw_invalid, "test.yaml".to_string()).unwrap();
        assert!(matches!(
            normalized_invalid.check_dependencies("workflow1").err(),
            Some(DependencyError::MissingDependency { .. })
        ));
    }

    #[test]
    fn test_error_display() {
        let err = NormalizationError::UnsupportedVersion {
            version: "2.0.0".to_string(),
        };
        assert_eq!(
            format!("{}", err),
            "Unsupported Arazzo version: 2.0.0"
        );

        let err = DependencyError::CycleDetected {
            cycle: vec!["a".to_string(), "b".to_string()],
        };
        assert!(format!("{}", err).contains("Cycle detected"));
    }

    #[test]
    fn test_unsupported_version() {
        let yaml = r#"
arazzo: 2.0.0
info:
  title: Test
  version: 1.0.0
sourceDescriptions:
  - name: api
    url: openapi.yaml
workflows:
  - workflowId: test
    steps:
      - stepId: step1
        operationId: testOp
"#;

        let raw: ArazzoDescription = serde_yaml::from_str(yaml).unwrap();
        let result = NormalizedArazzo::new(raw, "test.yaml".to_string());
        assert!(matches!(
            result.err(),
            Some(NormalizationError::UnsupportedVersion { .. })
        ));
    }
}
