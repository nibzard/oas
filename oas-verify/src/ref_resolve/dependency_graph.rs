//! Cross-specification dependency graph
//!
//! This module provides functionality for building and visualizing dependency
//! graphs between multiple OpenAPI documents and Arazzo workflows.

use crate::ref_resolve::{RefError, parse_ref};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// A node in the dependency graph
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GraphNode {
    /// OpenAPI specification document
    OpenApiSpec(String),
    /// Arazzo workflow document
    ArazzoWorkflow(String),
}

impl GraphNode {
    /// Get the URL/identifier for this node
    pub fn url(&self) -> &str {
        match self {
            GraphNode::OpenApiSpec(url) => url,
            GraphNode::ArazzoWorkflow(url) => url,
        }
    }

    /// Create a display label for this node
    pub fn label(&self) -> String {
        match self {
            GraphNode::OpenApiSpec(url) => {
                // Extract filename from URL
                url.split('/')
                    .last()
                    .unwrap_or(url)
                    .to_string()
            }
            GraphNode::ArazzoWorkflow(url) => {
                format!("WF:{}", url.split('/').last().unwrap_or(url))
            }
        }
    }
}

/// A directed edge in the dependency graph
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphEdge {
    /// Source node (the referrer)
    pub from: GraphNode,
    /// Target node (the referenced)
    pub to: GraphNode,
    /// The $ref that created this edge
    pub ref_value: String,
    /// JSON Pointer location within the source document
    pub location: String,
    /// Type of reference (schema, parameter, response, etc.)
    pub ref_type: RefType,
}

/// The type of component being referenced
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefType {
    /// Schema component
    Schema,
    /// Parameter component
    Parameter,
    /// Response component
    Response,
    /// Example component
    Example,
    /// Request body
    RequestBody,
    /// Header component
    Header,
    /// Security scheme
    SecurityScheme,
    /// Link component
    Link,
    /// Callback component
    Callback,
    /// Path item reference
    PathItem,
    /// Unknown or other reference type
    Unknown(String),
}

impl RefType {
    /// Extract the reference type from a $ref value
    pub fn from_ref(ref_value: &str) -> Self {
        let lower = ref_value.to_lowercase();
        if lower.contains("/schemas/") || lower.contains("#/components/schemas/") {
            RefType::Schema
        } else if lower.contains("/parameters/") || lower.contains("#/components/parameters/") {
            RefType::Parameter
        } else if lower.contains("/responses/") || lower.contains("#/components/responses/") {
            RefType::Response
        } else if lower.contains("/examples/") || lower.contains("#/components/examples/") {
            RefType::Example
        } else if lower.contains("/requestbodies/") || lower.contains("#/components/requestbodies/") {
            RefType::RequestBody
        } else if lower.contains("/headers/") || lower.contains("#/components/headers/") {
            RefType::Header
        } else if lower.contains("/securityschemes/") || lower.contains("#/components/securityschemes/") {
            RefType::SecurityScheme
        } else if lower.contains("/links/") || lower.contains("#/components/links/") {
            RefType::Link
        } else if lower.contains("/callbacks/") || lower.contains("#/components/callbacks/") {
            RefType::Callback
        } else if lower.contains("/paths/") {
            RefType::PathItem
        } else {
            RefType::Unknown(ref_value.to_string())
        }
    }

    /// Get the component type name as a string
    pub fn as_str(&self) -> &str {
        match self {
            RefType::Schema => "schema",
            RefType::Parameter => "parameter",
            RefType::Response => "response",
            RefType::Example => "example",
            RefType::RequestBody => "request body",
            RefType::Header => "header",
            RefType::SecurityScheme => "security scheme",
            RefType::Link => "link",
            RefType::Callback => "callback",
            RefType::PathItem => "path item",
            RefType::Unknown(_) => "unknown",
        }
    }
}

impl GraphEdge {
    /// Create a new graph edge
    pub fn new(from: GraphNode, to: GraphNode, ref_value: String, location: String) -> Self {
        let ref_type = RefType::from_ref(&ref_value);
        Self { from, to, ref_value, location, ref_type }
    }
}

/// Dependency graph showing relationships between specs
#[derive(Debug, Clone)]
pub struct DependencyGraph {
    /// All nodes in the graph
    nodes: HashSet<GraphNode>,
    /// All edges in the graph (dependencies)
    edges: Vec<GraphEdge>,
    /// Adjacency list for efficient traversal
    adjacency: HashMap<GraphNode, Vec<GraphNode>>,
    /// Reverse adjacency list (who depends on me)
    reverse_adjacency: HashMap<GraphNode, Vec<GraphNode>>,
}

impl DependencyGraph {
    /// Create a new empty dependency graph
    pub fn new() -> Self {
        Self {
            nodes: HashSet::new(),
            edges: Vec::new(),
            adjacency: HashMap::new(),
            reverse_adjacency: HashMap::new(),
        }
    }

    /// Add a node to the graph
    pub fn add_node(&mut self, node: GraphNode) {
        self.nodes.insert(node.clone());
        self.adjacency.entry(node.clone()).or_insert_with(Vec::new);
        self.reverse_adjacency.entry(node).or_insert_with(Vec::new);
    }

    /// Add an edge (dependency) to the graph
    pub fn add_edge(&mut self, edge: GraphEdge) {
        // Ensure both nodes exist
        self.add_node(edge.from.clone());
        self.add_node(edge.to.clone());

        // Add edge
        self.edges.push(edge.clone());

        // Update adjacency lists
        self.adjacency
            .entry(edge.from.clone())
            .or_insert_with(Vec::new)
            .push(edge.to.clone());

        self.reverse_adjacency
            .entry(edge.to)
            .or_insert_with(Vec::new)
            .push(edge.from);
    }

    /// Get all nodes in the graph
    pub fn nodes(&self) -> &HashSet<GraphNode> {
        &self.nodes
    }

    /// Get all edges in the graph
    pub fn edges(&self) -> &[GraphEdge] {
        &self.edges
    }

    /// Get dependencies for a node (what this node references)
    pub fn dependencies(&self, node: &GraphNode) -> Vec<&GraphNode> {
        self.adjacency
            .get(node)
            .map(|v| v.iter().collect())
            .unwrap_or_default()
    }

    /// Get dependents for a node (what references this node)
    pub fn dependents(&self, node: &GraphNode) -> Vec<&GraphNode> {
        self.reverse_adjacency
            .get(node)
            .map(|v| v.iter().collect())
            .unwrap_or_default()
    }

    /// Detect circular dependencies using DFS
    pub fn detect_cycles(&self) -> Vec<Vec<GraphNode>> {
        let mut cycles = Vec::new();
        let mut visited = HashSet::new();
        let mut rec_stack = HashSet::new();
        let mut path = Vec::new();

        for node in &self.nodes {
            if !visited.contains(node) {
                self.dfs_detect_cycles(node, &mut visited, &mut rec_stack, &mut path, &mut cycles);
            }
        }

        cycles
    }

    /// DFS helper for cycle detection
    fn dfs_detect_cycles(
        &self,
        node: &GraphNode,
        visited: &mut HashSet<GraphNode>,
        rec_stack: &mut HashSet<GraphNode>,
        path: &mut Vec<GraphNode>,
        cycles: &mut Vec<Vec<GraphNode>>,
    ) {
        visited.insert(node.clone());
        rec_stack.insert(node.clone());
        path.push(node.clone());

        if let Some(neighbors) = self.adjacency.get(node) {
            for neighbor in neighbors {
                if !visited.contains(neighbor) {
                    self.dfs_detect_cycles(neighbor, visited, rec_stack, path, cycles);
                } else if rec_stack.contains(neighbor) {
                    // Found a cycle - extract it from the path
                    if let Some(cycle_start) = path.iter().position(|n| n == neighbor) {
                        let cycle: Vec<GraphNode> = path[cycle_start..].to_vec();
                        cycles.push(cycle);
                    }
                }
            }
        }

        path.pop();
        rec_stack.remove(node);
    }

    /// Get topological sort order (fails if graph has cycles)
    pub fn topological_sort(&self) -> Result<Vec<GraphNode>, String> {
        let cycles = self.detect_cycles();
        if !cycles.is_empty() {
            return Err(format!("Graph has {} cycles", cycles.len()));
        }

        let mut in_degree: HashMap<GraphNode, usize> = HashMap::new();
        for node in &self.nodes {
            in_degree.insert(node.clone(), 0);
        }

        // Calculate in-degrees
        for edge in &self.edges {
            *in_degree.entry(edge.to.clone()).or_insert(0) += 1;
        }

        // Kahn's algorithm
        let mut queue: Vec<GraphNode> = in_degree
            .iter()
            .filter(|(_, &degree)| degree == 0)
            .map(|(node, _)| node.clone())
            .collect();

        let mut result = Vec::new();

        while let Some(node) = queue.pop() {
            result.push(node.clone());
            if let Some(neighbors) = self.adjacency.get(&node) {
                for neighbor in neighbors {
                    if let Some(degree) = in_degree.get_mut(neighbor) {
                        *degree -= 1;
                        if *degree == 0 {
                            queue.push(neighbor.clone());
                        }
                    }
                }
            }
        }

        Ok(result)
    }

    /// Generate DOT format graph visualization
    pub fn to_dot(&self) -> String {
        let mut output = String::from("digraph dependencies {\n");
        output.push_str("  rankdir=LR;\n");
        output.push_str("  node [shape=box, style=rounded];\n\n");

        // Define nodes with labels
        for node in &self.nodes {
            let label = node.label();
            let style = match node {
                GraphNode::OpenApiSpec(_) => "shape=box,style=rounded",
                GraphNode::ArazzoWorkflow(_) => "shape=ellipse,style=filled,fillcolor=lightblue",
            };
            output.push_str(&format!(
                "  \"{}\" [label=\"{}\", {}];\n",
                escape_dot_label(node.url()),
                escape_dot_label(&label),
                style
            ));
        }

        output.push_str("\n");

        // Add edges
        for edge in &self.edges {
            output.push_str(&format!(
                "  \"{}\" -> \"{}\" [label=\"{}\"];\n",
                escape_dot_label(edge.from.url()),
                escape_dot_label(edge.to.url()),
                escape_dot_label(&edge.ref_value)
            ));
        }

        output.push_str("}\n");
        output
    }

    /// Generate Mermaid format graph visualization
    pub fn to_mermaid(&self) -> String {
        let mut output = String::from("graph LR\n");

        // Add edges with labels
        for edge in &self.edges {
            let from_id = sanitize_mermaid_id(edge.from.url());
            let to_id = sanitize_mermaid_id(edge.to.url());
            let label = sanitize_mermaid_id(&edge.ref_value);
            output.push_str(&format!("  {}[\"{}\"] -->|\"{}\"| {}[\"{}\"]\n",
                from_id,
                escape_mermaid_label(&edge.from.label()),
                label,
                to_id,
                escape_mermaid_label(&edge.to.label())
            ));
        }

        // Add isolated nodes
        for node in &self.nodes {
            let has_incoming = self.edges.iter().any(|e| &e.to == node);
            let has_outgoing = self.edges.iter().any(|e| &e.from == node);
            if !has_incoming && !has_outgoing {
                let id = sanitize_mermaid_id(node.url());
                output.push_str(&format!("  {}[\"{}\"]\n",
                    id,
                    escape_mermaid_label(&node.label())
                ));
            }
        }

        output
    }

    /// Get statistics about the graph
    pub fn stats(&self) -> GraphStats {
        let mut spec_count = 0;
        let mut workflow_count = 0;

        for node in &self.nodes {
            match node {
                GraphNode::OpenApiSpec(_) => spec_count += 1,
                GraphNode::ArazzoWorkflow(_) => workflow_count += 1,
            }
        }

        let cycles = self.detect_cycles();

        GraphStats {
            total_nodes: self.nodes.len(),
            openapi_specs: spec_count,
            arazzo_workflows: workflow_count,
            total_edges: self.edges.len(),
            cycles: cycles.len(),
            has_cycles: !cycles.is_empty(),
        }
    }

    /// Analyze cycles and provide refactoring suggestions
    pub fn analyze_cycles_with_suggestions(&self) -> Vec<CycleAnalysis> {
        let cycles = self.detect_cycles();
        cycles.into_iter().map(|cycle| {
            // Find the edges that form this cycle
            let cycle_edges: Vec<&GraphEdge> = cycle.windows(2)
                .map(|pair| {
                    self.edges.iter()
                        .find(|e| &e.from == &pair[0] && &e.to == &pair[1])
                        .unwrap_or_else(|| {
                            // Fallback: find any edge from the first node
                            self.edges.iter()
                                .find(|e| &e.from == &pair[0])
                                .expect("Edge should exist for cycle")
                        })
                })
                .collect();

            // Add the edge that closes the cycle
            let closing_edge = self.edges.iter()
                .find(|e| &e.from == cycle.last().unwrap() && &e.to == cycle.first().unwrap());

            let mut all_edges = cycle_edges;
            if let Some(edge) = closing_edge {
                all_edges.push(edge);
            }

            // Generate refactoring suggestions based on cycle patterns
            let suggestions = generate_refactoring_suggestions(&cycle, &all_edges);

            CycleAnalysis {
                cycle: cycle.clone(),
                edges: all_edges.into_iter().cloned().collect(),
                suggestions,
            }
        }).collect()
    }
}

impl Default for DependencyGraph {
    fn default() -> Self {
        Self::new()
    }
}

/// Statistics about the dependency graph
#[derive(Debug, Clone)]
pub struct GraphStats {
    /// Total number of nodes
    pub total_nodes: usize,
    /// Number of OpenAPI spec nodes
    pub openapi_specs: usize,
    /// Number of Arazzo workflow nodes
    pub arazzo_workflows: usize,
    /// Total number of edges (dependencies)
    pub total_edges: usize,
    /// Number of cycles detected
    pub cycles: usize,
    /// Whether the graph has any cycles
    pub has_cycles: bool,
}

/// Detailed analysis of a cycle with refactoring suggestions
#[derive(Debug, Clone)]
pub struct CycleAnalysis {
    /// The cycle path (list of nodes)
    pub cycle: Vec<GraphNode>,
    /// Edges that form the cycle
    pub edges: Vec<GraphEdge>,
    /// Refactoring suggestions
    pub suggestions: Vec<RefactoringSuggestion>,
}

/// A refactoring suggestion for breaking a cycle
#[derive(Debug, Clone)]
pub struct RefactoringSuggestion {
    /// Type of refactoring
    pub suggestion_type: RefactoringType,
    /// Title of the suggestion
    pub title: String,
    /// Detailed description
    pub description: String,
    /// Which edge this suggestion applies to
    pub edge_index: Option<usize>,
    /// Example code/changes
    pub example: String,
}

/// Type of refactoring suggestion
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefactoringType {
    /// Extract shared component to new spec
    ExtractShared,
    /// Inline the component instead of referencing
    InlineComponent,
    /// Use absolute reference path
    UseAbsoluteRef,
    /// Reverse the dependency direction
    ReverseDependency,
    /// Other generic suggestion
    Other,
}

/// Generate refactoring suggestions based on cycle patterns
fn generate_refactoring_suggestions(
    cycle: &[GraphNode],
    edges: &[&GraphEdge],
) -> Vec<RefactoringSuggestion> {
    let mut suggestions = Vec::new();

    if cycle.len() == 2 {
        // Two-node cycle (A <-> B)
        let edge_a = edges.first();
        let _edge_b = edges.get(1);

        // Suggestion 1: Extract shared components
        suggestions.push(RefactoringSuggestion {
            suggestion_type: RefactoringType::ExtractShared,
            title: "Extract shared components to common spec".to_string(),
            description: format!(
                "Create a new common specification file (e.g., 'common.yaml') \
                and move shared components referenced by both {} and {} into it. \
                This breaks the circular dependency by having both specs depend on \
                the common spec instead of each other.",
                cycle[0].label(),
                cycle[1].label()
            ),
            edge_index: None,
            example: format!(
                "# common.yaml\n\
                components:\n\
                  schemas:\n\
                    SharedComponent:\n\
                      type: object\n\
                      # ... shared definition\n\n\
                # In both {} and {}:\n\
                components:\n\
                  schemas:\n\
                    MyComponent:\n\
                      $ref: 'common.yaml#/components/schemas/SharedComponent'",
                cycle[0].label(),
                cycle[1].label()
            ),
        });

        // Suggestion 2: Inline one component
        if let Some(edge) = edge_a {
            suggestions.push(RefactoringSuggestion {
                suggestion_type: RefactoringType::InlineComponent,
                title: format!("Inline component in {}", edge.from.label()),
                description: format!(
                    "Instead of referencing the {} from {}, \
                    inline the component definition directly. This removes \
                    the dependency while keeping the same schema structure.",
                    edge.to.label(),
                    edge.from.label()
                ),
                edge_index: Some(0),
                example: format!(
                    "# Before in {}:\n\
                    MyComponent:\n\
                      $ref: '{}'\n\n\
                    # After:\n\
                    MyComponent:\n\
                      type: object\n\
                      # ... inline the full definition here",
                    edge.from.label(),
                    edge.ref_value
                ),
            });
        }
    } else {
        // Multi-node cycle (A -> B -> C -> ... -> A)
        suggestions.push(RefactoringSuggestion {
            suggestion_type: RefactoringType::ExtractShared,
            title: "Extract shared components to break circular chain".to_string(),
            description: format!(
                "The cycle involves {} specifications. Identify components \
                that are referenced multiple times in the chain and extract them \
                to a common specification. This will break the circular dependency.",
                cycle.len()
            ),
            edge_index: None,
            example: format!(
                "# Identify the most commonly referenced component type\n\
                # and move it to common.yaml\n\
                # Then update all references to use: $ref: 'common.yaml#/components/...'\n\
                \n\
                # Cycle path:\n  {}\n\
                # Review each edge and consider extraction",
                cycle.iter()
                    .map(|n| n.label())
                    .collect::<Vec<_>>()
                    .join(" → ")
            ),
        });
    }

    // Analyze edge types for specific suggestions
    for (i, edge) in edges.iter().enumerate() {
        match edge.ref_type {
            RefType::Schema => {
                suggestions.push(RefactoringSuggestion {
                    suggestion_type: RefactoringType::UseAbsoluteRef,
                    title: format!("Use schema composition instead of $ref"),
                    description: format!(
                        "The reference '{}' in {} uses schema references. \
                        Consider using schema composition keywords (allOf, anyOf, oneOf) \
                        to combine schemas without creating direct dependencies.",
                        edge.ref_value,
                        edge.from.label()
                    ),
                    edge_index: Some(i),
                    example: "# Instead of:\n\
                        MySchema:\n\
                          $ref: 'other.yaml#/components/schemas/Other'\n\n\
                        # Consider:\n\
                        MySchema:\n\
                          allOf:\n\
                            - $ref: 'common.yaml#/components/schemas/Base'\n\
                            - type: object\n\
                              properties:\n\
                                # ... additional properties".to_string(),
                });
            }
            RefType::Parameter => {
                suggestions.push(RefactoringSuggestion {
                    suggestion_type: RefactoringType::InlineComponent,
                    title: format!("Inline parameter definition"),
                    description: format!(
                        "Parameters are typically small and self-contained. \
                        Consider inlining the parameter definition in {} instead of \
                        referencing {}.",
                        edge.from.label(),
                        edge.to.label()
                    ),
                    edge_index: Some(i),
                    example: "# Inline the parameter:\n\
                        parameters:\n\
                          - name: myParam\n\
                            in: query\n\
                            schema:\n\
                              type: string".to_string(),
                });
            }
            _ => {
                // Generic suggestion for other ref types
            }
        }
    }

    // If we have too many suggestions, limit to the most relevant ones
    if suggestions.len() > 5 {
        suggestions.truncate(5);
    }

    suggestions
}

/// Extract dependency graph from a document
///
/// Scans a document for $ref values and builds a dependency graph
/// showing relationships between documents.
pub fn extract_dependencies(
    doc_url: &str,
    doc: &Value,
    graph: &mut DependencyGraph,
) -> Result<(), RefError> {
    let current_node = GraphNode::OpenApiSpec(doc_url.to_string());
    graph.add_node(current_node.clone());

    extract_dependencies_recursive(doc, &current_node, doc_url, graph, &mut HashSet::new())
}

/// Recursive helper for dependency extraction
fn extract_dependencies_recursive(
    value: &Value,
    current_node: &GraphNode,
    current_url: &str,
    graph: &mut DependencyGraph,
    visited: &mut HashSet<String>,
) -> Result<(), RefError> {
    match value {
        Value::Object(map) => {
            // Check for $ref
            if let Some(ref_value) = map.get("$ref") {
                if let Some(ref_str) = ref_value.as_str() {
                    if let Ok((uri, _)) = parse_ref(ref_str) {
                        if let Some(uri_str) = uri {
                            // This is a cross-spec reference
                            let target_node = GraphNode::OpenApiSpec(uri_str.clone());

                            // Create edge for this dependency
                            let edge = GraphEdge::new(
                                current_node.clone(),
                                target_node.clone(),
                                ref_str.to_string(),
                                "".to_string(), // Could track JSON Pointer path here
                            );

                            graph.add_edge(edge);

                            // Prevent infinite recursion
                            let edge_key = format!("{}->{}", current_url, uri_str);
                            if !visited.contains(&edge_key) {
                                visited.insert(edge_key);
                                // Note: We don't recursively load referenced docs here
                                // because we don't have access to the document registry
                            }
                        }
                    }
                }
            }

            // Recurse into all values
            for (_key, val) in map {
                extract_dependencies_recursive(val, current_node, current_url, graph, visited)?;
            }
        }
        Value::Array(arr) => {
            for item in arr {
                extract_dependencies_recursive(item, current_node, current_url, graph, visited)?;
            }
        }
        _ => {} // Primitives have no dependencies
    }

    Ok(())
}

/// Escape a label for DOT format
fn escape_dot_label(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

/// Sanitize an ID for Mermaid format
fn sanitize_mermaid_id(s: &str) -> String {
    s.replace(|c: char| !c.is_alphanumeric() && c != '_' && c != '-', "_")
}

/// Escape a label for Mermaid format
fn escape_mermaid_label(s: &str) -> String {
    s.replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_graph_node_label() {
        let spec = GraphNode::OpenApiSpec("https://example.com/api/v1/openapi.yaml".to_string());
        assert_eq!(spec.label(), "openapi.yaml");

        let workflow = GraphNode::ArazzoWorkflow("workflows/my-workflow.yaml".to_string());
        assert_eq!(workflow.label(), "WF:my-workflow.yaml");
    }

    #[test]
    fn test_empty_graph() {
        let graph = DependencyGraph::new();
        assert_eq!(graph.nodes().len(), 0);
        assert_eq!(graph.edges().len(), 0);
        assert_eq!(graph.stats().total_nodes, 0);
        assert_eq!(graph.stats().total_edges, 0);
    }

    #[test]
    fn test_add_node() {
        let mut graph = DependencyGraph::new();
        let node = GraphNode::OpenApiSpec("test.yaml".to_string());
        graph.add_node(node.clone());
        assert_eq!(graph.nodes().len(), 1);
        assert!(graph.nodes().contains(&node));
    }

    #[test]
    fn test_add_edge() {
        let mut graph = DependencyGraph::new();
        let from = GraphNode::OpenApiSpec("doc1.yaml".to_string());
        let to = GraphNode::OpenApiSpec("doc2.yaml".to_string());
        let edge = GraphEdge::new(
            from.clone(),
            to.clone(),
            "#/components/schemas/Shared".to_string(),
            "/components/schemas/User".to_string(),
        );

        graph.add_edge(edge);

        assert_eq!(graph.nodes().len(), 2);
        assert_eq!(graph.edges().len(), 1);
        assert_eq!(graph.dependencies(&from).len(), 1);
        assert_eq!(graph.dependents(&to).len(), 1);
    }

    #[test]
    fn test_no_cycles() {
        let mut graph = DependencyGraph::new();
        let a = GraphNode::OpenApiSpec("a.yaml".to_string());
        let b = GraphNode::OpenApiSpec("b.yaml".to_string());
        let c = GraphNode::OpenApiSpec("c.yaml".to_string());

        graph.add_edge(GraphEdge::new(
            a.clone(),
            b.clone(),
            "ref1".to_string(),
            "loc1".to_string(),
        ));
        graph.add_edge(GraphEdge::new(
            b.clone(),
            c.clone(),
            "ref2".to_string(),
            "loc2".to_string(),
        ));

        let cycles = graph.detect_cycles();
        assert_eq!(cycles.len(), 0);
        assert!(!graph.stats().has_cycles);
    }

    #[test]
    fn test_detect_cycle_two_nodes() {
        let mut graph = DependencyGraph::new();
        let a = GraphNode::OpenApiSpec("a.yaml".to_string());
        let b = GraphNode::OpenApiSpec("b.yaml".to_string());

        graph.add_edge(GraphEdge::new(
            a.clone(),
            b.clone(),
            "ref1".to_string(),
            "loc1".to_string(),
        ));
        graph.add_edge(GraphEdge::new(
            b.clone(),
            a.clone(),
            "ref2".to_string(),
            "loc2".to_string(),
        ));

        let cycles = graph.detect_cycles();
        assert_eq!(cycles.len(), 1);
        assert!(graph.stats().has_cycles);
    }

    #[test]
    fn test_detect_cycle_three_nodes() {
        let mut graph = DependencyGraph::new();
        let a = GraphNode::OpenApiSpec("a.yaml".to_string());
        let b = GraphNode::OpenApiSpec("b.yaml".to_string());
        let c = GraphNode::OpenApiSpec("c.yaml".to_string());

        graph.add_edge(GraphEdge::new(
            a.clone(),
            b.clone(),
            "ref1".to_string(),
            "loc1".to_string(),
        ));
        graph.add_edge(GraphEdge::new(
            b.clone(),
            c.clone(),
            "ref2".to_string(),
            "loc2".to_string(),
        ));
        graph.add_edge(GraphEdge::new(
            c.clone(),
            a.clone(),
            "ref3".to_string(),
            "loc3".to_string(),
        ));

        let cycles = graph.detect_cycles();
        assert_eq!(cycles.len(), 1);
        assert_eq!(cycles[0].len(), 3);
    }

    #[test]
    fn test_topological_sort() {
        let mut graph = DependencyGraph::new();
        let a = GraphNode::OpenApiSpec("a.yaml".to_string());
        let b = GraphNode::OpenApiSpec("b.yaml".to_string());
        let c = GraphNode::OpenApiSpec("c.yaml".to_string());

        graph.add_edge(GraphEdge::new(a.clone(), b.clone(), "ref".to_string(), "loc".to_string()));
        graph.add_edge(GraphEdge::new(b.clone(), c.clone(), "ref".to_string(), "loc".to_string()));

        let order = graph.topological_sort().unwrap();
        let pos_a = order.iter().position(|x| x == &a).unwrap();
        let pos_b = order.iter().position(|x| x == &b).unwrap();
        let pos_c = order.iter().position(|x| x == &c).unwrap();
        assert!(pos_a < pos_b);
        assert!(pos_b < pos_c);
    }

    #[test]
    fn test_topological_sort_fails_with_cycle() {
        let mut graph = DependencyGraph::new();
        let a = GraphNode::OpenApiSpec("a.yaml".to_string());
        let b = GraphNode::OpenApiSpec("b.yaml".to_string());

        graph.add_edge(GraphEdge::new(a.clone(), b.clone(), "ref".to_string(), "loc".to_string()));
        graph.add_edge(GraphEdge::new(b.clone(), a.clone(), "ref".to_string(), "loc".to_string()));

        let result = graph.topological_sort();
        assert!(result.is_err());
    }

    #[test]
    fn test_to_dot() {
        let mut graph = DependencyGraph::new();
        let a = GraphNode::OpenApiSpec("a.yaml".to_string());
        let b = GraphNode::OpenApiSpec("b.yaml".to_string());

        graph.add_edge(GraphEdge::new(
            a.clone(),
            b.clone(),
            "#/components/schemas/X".to_string(),
            "loc".to_string(),
        ));

        let dot = graph.to_dot();
        assert!(dot.contains("digraph dependencies"));
        assert!(dot.contains("a.yaml"));
        assert!(dot.contains("b.yaml"));
        assert!(dot.contains("->"));
    }

    #[test]
    fn test_to_mermaid() {
        let mut graph = DependencyGraph::new();
        let a = GraphNode::OpenApiSpec("a.yaml".to_string());
        let b = GraphNode::OpenApiSpec("b.yaml".to_string());

        graph.add_edge(GraphEdge::new(
            a.clone(),
            b.clone(),
            "#/components/schemas/X".to_string(),
            "loc".to_string(),
        ));

        let mermaid = graph.to_mermaid();
        assert!(mermaid.contains("graph LR"));
        assert!(mermaid.contains("a.yaml"));
        assert!(mermaid.contains("b.yaml"));
        assert!(mermaid.contains("-->"));
    }

    #[test]
    fn test_extract_dependencies_simple() {
        let doc = json!({
            "openapi": "3.1.0",
            "components": {
                "schemas": {
                    "User": {
                        "type": "object",
                        "properties": {
                            "profile": {"$ref": "common.yaml#/components/schemas/Profile"}
                        }
                    }
                }
            }
        });

        let mut graph = DependencyGraph::new();
        extract_dependencies("main.yaml", &doc, &mut graph).unwrap();

        // Should have 2 nodes (main.yaml and common.yaml) and 1 edge
        assert_eq!(graph.nodes().len(), 2);
        assert_eq!(graph.edges().len(), 1);

        let edge = &graph.edges()[0];
        assert_eq!(edge.from.url(), "main.yaml");
        assert_eq!(edge.to.url(), "common.yaml");
    }

    #[test]
    fn test_extract_dependencies_multiple_refs() {
        let doc = json!({
            "components": {
                "schemas": {
                    "A": {"$ref": "common1.yaml#/components/schemas/X"},
                    "B": {"$ref": "common2.yaml#/components/schemas/Y"}
                }
            }
        });

        let mut graph = DependencyGraph::new();
        extract_dependencies("main.yaml", &doc, &mut graph).unwrap();

        assert_eq!(graph.edges().len(), 2);
    }

    #[test]
    fn test_graph_stats() {
        let mut graph = DependencyGraph::new();
        let spec = GraphNode::OpenApiSpec("spec.yaml".to_string());
        let workflow = GraphNode::ArazzoWorkflow("workflow.yaml".to_string());

        graph.add_node(spec);
        graph.add_node(workflow);

        let stats = graph.stats();
        assert_eq!(stats.total_nodes, 2);
        assert_eq!(stats.openapi_specs, 1);
        assert_eq!(stats.arazzo_workflows, 1);
        assert_eq!(stats.total_edges, 0);
        assert!(!stats.has_cycles);
    }

    #[test]
    fn test_ref_type_detection() {
        assert_eq!(RefType::from_ref("#/components/schemas/User"), RefType::Schema);
        assert_eq!(RefType::from_ref("common.yaml#/components/schemas/User"), RefType::Schema);
        assert_eq!(RefType::from_ref("#/components/parameters/Param1"), RefType::Parameter);
        assert_eq!(RefType::from_ref("#/components/responses/Resp1"), RefType::Response);
        assert_eq!(RefType::from_ref("#/paths/~1users"), RefType::PathItem);
        assert_eq!(matches!(RefType::from_ref("#/unknown/foo"), RefType::Unknown(_)), true);
    }

    #[test]
    fn test_analyze_cycles_with_suggestions_two_nodes() {
        let mut graph = DependencyGraph::new();
        let a = GraphNode::OpenApiSpec("users.yaml".to_string());
        let b = GraphNode::OpenApiSpec("common.yaml".to_string());

        graph.add_edge(GraphEdge::new(
            a.clone(),
            b.clone(),
            "#/components/schemas/User".to_string(),
            "/components/schemas/Profile".to_string(),
        ));
        graph.add_edge(GraphEdge::new(
            b.clone(),
            a.clone(),
            "#/components/schemas/Profile".to_string(),
            "/components/schemas/BaseUser".to_string(),
        ));

        let analyses = graph.analyze_cycles_with_suggestions();
        assert_eq!(analyses.len(), 1);

        let analysis = &analyses[0];
        assert_eq!(analysis.cycle.len(), 2);
        assert_eq!(analysis.edges.len(), 2);
        assert!(!analysis.suggestions.is_empty());

        // Should suggest extracting shared components
        let has_extract_suggestion = analysis.suggestions.iter()
            .any(|s| matches!(s.suggestion_type, RefactoringType::ExtractShared));
        assert!(has_extract_suggestion);
    }

    #[test]
    fn test_analyze_cycles_with_suggestions_three_nodes() {
        let mut graph = DependencyGraph::new();
        let a = GraphNode::OpenApiSpec("a.yaml".to_string());
        let b = GraphNode::OpenApiSpec("b.yaml".to_string());
        let c = GraphNode::OpenApiSpec("c.yaml".to_string());

        graph.add_edge(GraphEdge::new(
            a.clone(),
            b.clone(),
            "#/components/schemas/A".to_string(),
            "/components/schemas/A".to_string(),
        ));
        graph.add_edge(GraphEdge::new(
            b.clone(),
            c.clone(),
            "#/components/schemas/B".to_string(),
            "/components/schemas/B".to_string(),
        ));
        graph.add_edge(GraphEdge::new(
            c.clone(),
            a.clone(),
            "#/components/schemas/C".to_string(),
            "/components/schemas/C".to_string(),
        ));

        let analyses = graph.analyze_cycles_with_suggestions();
        assert_eq!(analyses.len(), 1);

        let analysis = &analyses[0];
        assert_eq!(analysis.cycle.len(), 3);
        assert!(!analysis.suggestions.is_empty());
    }

    #[test]
    fn test_refactoring_suggestion_content() {
        let mut graph = DependencyGraph::new();
        let a = GraphNode::OpenApiSpec("api.yaml".to_string());
        let b = GraphNode::OpenApiSpec("types.yaml".to_string());

        graph.add_edge(GraphEdge::new(
            a.clone(),
            b.clone(),
            "types.yaml#/components/schemas/User".to_string(),
            "/components/schemas/Profile".to_string(),
        ));
        graph.add_edge(GraphEdge::new(
            b.clone(),
            a.clone(),
            "api.yaml#/components/schemas/Base".to_string(),
            "/components/schemas/Base".to_string(),
        ));

        let analyses = graph.analyze_cycles_with_suggestions();
        let analysis = &analyses[0];

        // Check that suggestions have meaningful content
        for suggestion in &analysis.suggestions {
            assert!(!suggestion.title.is_empty());
            assert!(!suggestion.description.is_empty());
            // Should mention the files involved
            assert!(suggestion.description.contains("api.yaml") ||
                    suggestion.description.contains("types.yaml") ||
                    suggestion.title.contains("api.yaml") ||
                    suggestion.title.contains("types.yaml"));
        }
    }

    #[test]
    fn test_analyze_cycles_no_cycles() {
        let mut graph = DependencyGraph::new();
        let a = GraphNode::OpenApiSpec("a.yaml".to_string());
        let b = GraphNode::OpenApiSpec("b.yaml".to_string());

        graph.add_edge(GraphEdge::new(
            a.clone(),
            b.clone(),
            "#/components/schemas/A".to_string(),
            "/components/schemas/A".to_string(),
        ));

        let analyses = graph.analyze_cycles_with_suggestions();
        assert_eq!(analyses.len(), 0);
    }
}
