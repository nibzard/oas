# ADR-002: Arazzo AST Model Design

**Status:** Proposed
**Date:** 2026-01-06
**Context:** Phase 5 - Workflow/Tool Verification (Arazzo)
**Related Research:** [ARAZZO-RESEARCH.md](./ARAZZO-RESEARCH.md)

## Problem Statement

We need to design an internal AST model for Arazzo 1.0.1 workflow descriptions that:

1. Maps cleanly from YAML/JSON input via serde
2. Supports lossless normalization (same as OpenAPI model)
3. Enables efficient validation of cross-spec dependencies
4. Supports runtime expression resolution
5. Integrates with existing oas-verify architecture

## Decision: Serde-Based Rust AST with Extension Storage

### Chosen Approach

**Rust structs with serde deserialization, preserving extension fields and source location**

### Rationale

| Factor | Decision | Why |
|--------|----------|-----|
| **Parsing** | serde + serde_yaml | Same stack as OpenAPI; proven reliability |
| **Extensions** | `Map<String, Value>` field | Preserves x-* fields; allows tool-specific metadata |
| **Normalization** | Lossless intermediate repr | Matches OpenAPI model; enables canon.json output |
| **Validation** | Separate validation pass | Parser handles structure; validator handles semantics |
| **Runtime expressions** | Parsed AST + evaluator | Syntax validation at parse time; execution at runtime |
| **Cross-spec refs** | Lazy resolution with cache | Avoids circular dependency issues; efficient loading |

### Rejected Alternatives

1. **Separate enum for each step type**
   - ❌ operationId/operationPath/workflowId are mutually exclusive BUT need shared context
   - ❌ Would duplicate parameter/requestBody/criteria fields
   - ❌ More complex validation logic

2. **Fully evaluated model (expressions resolved)**
   - ❌ Cannot resolve without runtime context (workflow inputs, step outputs)
   - ❌ Loses original expression for debugging
   - ❌ Makes canonical output non-deterministic

3. **Separate Arazzo-specific parser (not serde)**
   - ❌ Reinvents well-tested YAML parsing
   - ❌ High maintenance burden
   - ❌ Error-prone edge cases

## Data Model

### Core Hierarchy

```
ArazzoDescription (root)
├── info: Info
├── sourceDescriptions: Vec<SourceDescription>
├── workflows: Vec<Workflow>
└── components: Option<Components>

Workflow
├── workflowId: String
├── dependsOn: Option<Vec<String>>
├── parameters: Option<Vec<Parameter>>
├── steps: Vec<Step>
└── outputs: Option<Outputs>

Step
├── stepId: String
├── operationTarget: OperationTarget  (enum)
├── parameters: Option<Vec<Parameter>>
├── requestBody: Option<RequestBody>
├── successCriteria: Option<Vec<Criterion>>
├── onSuccess: Option<Vec<SuccessAction>>
├── onFailure: Option<Vec<FailureAction>>
└── outputs: Option<Outputs>

OperationTarget (enum)
├── OperationId(String)
├── OperationPath(String)
└── WorkflowId(String)
```

### Rust Struct Definitions

```rust
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Root Arazzo description object
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArazzoDescription {
    pub arazzo: String,
    pub info: Info,
    pub source_descriptions: Vec<SourceDescription>,
    pub workflows: Vec<Workflow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Components>,
    /// Extension fields (x-*)
    #[serde(flatten, deserialize_with = "deserialize_extensions")]
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub extensions: HashMap<String, Value>,
}

/// Metadata about the Arazzo description
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Info {
    pub title: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(flatten)]
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub extensions: HashMap<String, Value>,
}

/// Reference to an external source description
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceDescription {
    pub name: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "type")]
    pub source_type: Option<String>,
    #[serde(flatten)]
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub extensions: HashMap<String, Value>,
}

/// A workflow definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Workflow {
    #[serde(rename = "workflowId")]
    pub workflow_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depends_on: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Value>,  // JSON Schema
    pub steps: Vec<Step>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Vec<Parameter>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_actions: Option<Vec<SuccessAction>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_actions: Option<Vec<FailureAction>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outputs: Option<Outputs>,
    #[serde(flatten)]
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub extensions: HashMap<String, Value>,
}

/// A single step in a workflow
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    #[serde(rename = "stepId")]
    pub step_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Exactly one of operationId, operationPath, workflowId required
    #[serde(flatten)]
    pub operation_target: OperationTarget,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Vec<Parameter>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_body: Option<RequestBody>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_criteria: Option<Vec<Criterion>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_success: Option<Vec<SuccessAction>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_failure: Option<Vec<FailureAction>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outputs: Option<Outputs>,
    #[serde(flatten)]
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub extensions: HashMap<String, Value>,
}

/// Target operation for a step (mutually exclusive fields)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OperationTarget {
    OperationId {
        #[serde(rename = "operationId")]
        operation_id: String,
    },
    OperationPath {
        #[serde(rename = "operationPath")]
        operation_path: String,
    },
    WorkflowId {
        #[serde(rename = "workflowId")]
        workflow_id: String,
    },
}

/// Parameter definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parameter {
    pub name: String,
    #[serde(rename = "in")]
    pub location: ParameterLocation,
    pub value: String,  // Runtime expression or literal
    #[serde(flatten)]
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub extensions: HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParameterLocation {
    Path,
    Query,
    Header,
    Cookie,
}

/// Request body definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    pub payload: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacements: Option<Vec<Replacement>>,
    #[serde(flatten)]
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub extensions: HashMap<String, Value>,
}

/// Replacement pointer in request body
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Replacement {
    pub target: String,  // JSON Pointer
    pub value: String,   // Runtime expression or literal
}

/// Criterion for success/failure evaluation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Criterion {
    pub condition: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "type")]
    pub criterion_type: Option<CriterionType>,
    #[serde(flatten)]
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub extensions: HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CriterionType {
    Simple,
    Regex,
    Jsonpath,
    Xpath,
}

/// Success action
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SuccessAction {
    #[serde(rename = "end")]
    End,
    #[serde(rename = "goto")]
    Goto { step_id: Option<String>, workflow_id: Option<String> },
}

/// Failure action
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum FailureAction {
    #[serde(rename = "end")]
    End,
    #[serde(rename = "goto")]
    Goto { step_id: Option<String>, workflow_id: Option<String> },
    #[serde(rename = "retry")]
    Retry {
        #[serde(skip_serializing_if = "Option::is_none")]
        retry_after: Option<u32>,
        #[serde(skip_serializing_if = "Option::is_none")]
        retry_limit: Option<u32>,
    },
}

/// Output mapping
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Outputs {
    #[serde(flatten)]
    pub outputs: HashMap<String, String>,  // name -> runtime expression
    #[serde(flatten)]
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub extensions: HashMap<String, Value>,
}

/// Reusable components
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Components {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inputs: Option<HashMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<HashMap<String, Parameter>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success_actions: Option<HashMap<String, SuccessAction>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure_actions: Option<HashMap<String, FailureAction>>,
    #[serde(flatten)]
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub extensions: HashMap<String, Value>,
}
```

### Runtime Expression Model

```rust
/// Parsed runtime expression
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeExpression {
    // Base expressions
    Url,
    Method,
    StatusCode,

    // Request-scoped
    RequestHeader(String),
    RequestQuery(String),
    RequestPath(String),
    RequestBody { pointer: Option<String> },

    // Response-scoped
    ResponseHeader(String),
    ResponseBody { pointer: Option<String> },

    // Workflow-scoped
    Input(String),
    Output(String),
    StepOutput { step_id: String, output_name: String },
    WorkflowOutput { workflow_id: String, output_name: String },

    // References
    SourceDescription(String),
    Component(String),

    // Embedded string with multiple expressions
    Embedded(Vec<RuntimeExpressionPart>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeExpressionPart {
    Literal(String),
    Expression(Box<RuntimeExpression>),
}

/// Parse error for runtime expressions
#[derive(Debug, Clone)]
pub enum ExpressionParseError {
    InvalidSyntax(String),
    UnknownExpression(String),
    InvalidPointer(String),
}
```

### Normalized Representation

```rust
/// Normalized Arazzo description with resolved metadata
#[derive(Debug, Clone)]
pub struct NormalizedArazzo {
    pub raw: ArazzoDescription,
    pub source_location: String,
    pub version: ArazzoVersion,
    pub workflow_index: HashMap<String, usize>,  // workflowId -> index
    pub source_index: HashMap<String, usize>,     // source name -> index
    pub dependency_graph: DependencyGraph,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArazzoVersion {
    V1_0_0,
    V1_0_1,
}

/// Workflow dependency graph
#[derive(Debug, Clone)]
pub struct DependencyGraph {
    pub nodes: Vec<WorkflowNode>,
    pub edges: Vec<DependencyEdge>,
}

#[derive(Debug, Clone)]
pub struct WorkflowNode {
    pub workflow_id: String,
    pub dependencies: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct DependencyEdge {
    pub from: String,
    pub to: String,
}
```

## Validation Architecture

### Validation Pipeline

```
Parse (serde)
   ↓
Normalize (lossless)
   ↓
├──→ Structural validation (required fields, types)
├──→ ID uniqueness (workflowId, stepId, source name)
├──→ Reference resolution (operationId, operationPath, workflowId)
├──→ Runtime expression syntax validation
└──→ Dependency graph validation (cycle detection)
   ↓
Report + canonical output
```

### Validation Layers

| Layer | Responsibility | Rules |
|-------|---------------|-------|
| **Parse** | serde deserialization | Type checking, required fields |
| **Normalize** | Build indices | Uniqueness checks, cross-refs |
| **Structural** | Schema validation | Field constraints, mutual exclusivity |
| **Semantic** | Reference resolution | operationId, workflowId, expressions |
| **Dependency** | Graph validation | Cycle detection, topological sort |

## Integration with oas-verify

### Code Structure

```
oas-verify/
├── src/
│   ├── parse/
│   │   ├── mod.rs
│   │   ├── openapi.rs      # EXISTING
│   │   └── arazzo.rs       # NEW: Arazzo parsing
│   ├── normalize/
│   │   ├── mod.rs
│   │   ├── openapi.rs      # EXISTING
│   │   └── arazzo.rs       # NEW: Arazzo normalization
│   ├── rules/
│   │   ├── mod.rs
│   │   ├── oas31/          # EXISTING
│   │   └── arazzo/         # NEW: Arazzo rules
│   │       ├── mod.rs
│   │       ├── structural.rs
│   │       ├── references.rs
│   │       ├── expressions.rs
│   │       └── dependencies.rs
│   ├── runtime/
│   │   ├── mod.rs          # NEW: Runtime expressions
│   │   ├── parser.rs       # Expression parser
│   │   └── evaluator.rs    # Expression evaluator
│   └── arazzo/
│       ├── mod.rs          # NEW: Arazzo module
│       ├── validate.rs     # Main validation entry
│       └── report.rs       # Arazzo-specific reports
```

### Shared Components

```
┌─────────────────────────────────────────────────────────┐
│                    oas-verify workspace                  │
├─────────────────────────────────────────────────────────┤
│                                                          │
│  ┌──────────────┐      ┌──────────────┐                │
│  │  OpenAPI     │      │   Arazzo     │                │
│  │  Parser      │      │   Parser     │                │
│  └──────────────┘      └──────────────┘                │
│         │                      │                        │
│         └──────────┬───────────┘                        │
│                    ▼                                    │
│         ┌────────────────────┐                          │
│         │  Runtime Expr      │                          │
│         │  Parser/Eval       │                          │
│         └────────────────────┘                          │
│                    │                                    │
│                    ▼                                    │
│         ┌────────────────────┐                          │
│         │  Validation Engine │                          │
│         └────────────────────┘                          │
│                                                          │
└─────────────────────────────────────────────────────────┘
```

## Extension Handling

### Extension Fields

All structs support `x-*` extension fields via:

```rust
#[serde(flatten)]
#[serde(skip_serializing_if = "HashMap::is_empty")]
pub extensions: HashMap<String, Value>
```

**Preservation strategy:**
- Extensions stored losslessly in parsed model
- Pass through normalization unchanged
- Included in canonical output
- Validated for well-formedness (must be valid YAML/JSON)

### Reserved Prefixes

- `x-oai-`: OpenAPI Initiative reserved
- `x-oas-`: OpenAPI Specification reserved
- `x-arazzo`: Arazzo Specification reserved

## Security Considerations

| Threat | Impact | Mitigation |
|--------|--------|------------|
| **SSRF via sourceDescriptions** | Internal network scanning | URL allowlist; offline-by-default |
| **Infinite loops in workflows** | DoS | Cycle detection; max step limit |
| **Expression injection** | Data exfiltration | Syntax validation; context isolation |
| **Large payload attacks** | Memory exhaustion | Size limits; streaming validation |

## Performance Considerations

| Metric | Target | Strategy |
|--------|--------|----------|
| Parse time | <100ms for 1KB doc | serde zero-copy; lazy validation |
| ID lookup | O(1) | HashMap indices |
| Cycle detection | O(V+E) | DFS with early exit |
| Expression parse | <1μs per expr | Handwritten recursive descent |

## Estimated Effort

### Task Breakdown

| Task | Owner | Effort | Dependencies |
|------|-------|--------|--------------|
| 16A.2 AST model design (this ADR) | E1 | 1 day | None |
| 16B.1 Implement Rust structs | E1 | 2 days | This ADR |
| 16B.2 serde de/serialization | E1 | 2 days | 16B.1 |
| 16B.3 Normalization layer | E1 | 2 days | 16B.2 |
| 16B.4 Runtime expression parser | E2 | 3 days | This ADR |
| 16C.1 Structural validation | E2 | 2 days | 16B.3 |
| 16C.2 Reference resolution | E2 | 3 days | 16C.1 |
| 16C.3 Dependency validation | E2 | 2 days | 16C.2 |
| 16C.4 Expression validation | E2 | 2 days | 16C.3 |

**Total Phase 5A (Model + Validation):** ~17 developer-days

## Open Questions

1. **Should we support Arazzo 1.0.0?**
   - Recommendation: No, 1.0.1 only (current stable)

2. **Should workflowId validation be strict regex?**
   - Recommendation: Yes, `[A-Za-z0-9_\-]+` to match spec guidance

3. **Should we require all sourceDescriptions to resolve?**
   - Recommendation: Warning only (offline-by-default)

4. **Should expressions be validated for existence?**
   - Recommendation: Syntax only; runtime checks are separate

## References

- [Arazzo Specification v1.0.1](https://spec.openapis.org/arazzo/latest.html)
- [ARAZZO-RESEARCH.md](./ARAZZO-RESEARCH.md) - Detailed spec research
- [ADR-001: Proxy Architecture](./ADR-001-proxy-architecture.md) - ADR format reference
- [oas-verify SPEC.md](../SPEC.md) - Project specification

---

**Next Steps:**
1. Review and approve this ADR
2. Implement Rust structs (16B.1)
3. Implement serde de/serialization (16B.2)
