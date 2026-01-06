# Arazzo 1.0.1 Specification Research

**Task:** 16A.1 - Research Arazzo specification
**Date:** 2026-01-06
**Researcher:** Claude Code (task-master)

## Executive Summary

The **Arazzo Specification** (v1.0.1) is an OpenAPI Initiative standard that provides a language-agnostic mechanism for defining API workflows as sequences of calls with dependencies. It complements OpenAPI by adding workflow description capabilities for multi-step API interactions.

**Key Sources:**
- [Official Arazzo Specification v1.0.1](https://spec.openapis.org/arazzo/latest.html)
- [Arazzo Specification - OAI](https://www.openapis.org/arazzo-specification)
- [Swagger Blog: Arazzo Deep Dive](https://swagger.io/blog/the-arazzo-specification-a-deep-dive/)

---

## What is Arazzo?

Arazzo is a specification that:

1. **Defines workflow sequences** - Ordered sequences of API calls to achieve specific outcomes
2. **Articulates dependencies** - Expresses dependencies between API calls explicitly
3. **Complements OpenAPI** - Works alongside OpenAPI descriptions to document use cases
4. **Language-agnostic** - Standard format readable by both humans and machines
5. **Multi-spec support** - Can reference multiple OpenAPI specs and other Arazzo workflows

### Purpose

> "Being able to express specific sequences of calls and articulate the dependencies between them to achieve a particular goal is desirable in the context of API descriptions."

Arazzo enables:
- **Better developer experience** - Tells the "story" of how APIs work together
- **Workflow documentation** - Documents complex, multi-step API interactions
- **Testing automation** - Provides executable workflow descriptions
- **Multi-API orchestration** - Coordinates calls across different APIs

---

## Specification Structure

### Root Object: Arazzo Description

```yaml
arazzo: 1.0.1           # REQUIRED: Version of Arazzo Specification
info:                   # REQUIRED: Metadata about workflows
  title: string         # REQUIRED: Human-readable title
  summary: string       # Short summary
  description: string   # Detailed description (CommonMark supported)
  version: string       # REQUIRED: Document version identifier

sourceDescriptions:     # REQUIRED: List of source descriptions (OpenAPI/Arazzo)
  - name: string        # REQUIRED: Unique identifier for source
    url: string         # REQUIRED: URL to source (relative or absolute)
    type: string        # "openapi" or "arazzo"

workflows:              # REQUIRED: List of workflow objects
  - workflowId: string  # REQUIRED: Unique workflow identifier
    # ... workflow fields

components:             # OPTIONAL: Reusable objects
  inputs: {}            # Reusable input schemas
  parameters: {}        # Reusable parameters
  successActions: {}    # Reusable success actions
  failureActions: {}    # Reusable failure actions
```

### Key Objects

#### 1. Info Object
Metadata about the Arazzo description (title, version, description).

#### 2. Source Description Object
References to external API descriptions (OpenAPI specs or other Arazzo workflows).

```yaml
name: petStoreDescription
url: https://example.com/openapi.yaml
type: openapi
```

#### 3. Workflow Object
Defines a sequence of steps to achieve an objective.

**Fields:**
- `workflowId` (required): Unique identifier
- `summary` / `description`: Workflow documentation
- `inputs`: JSON Schema for workflow input parameters
- `dependsOn`: List of workflowIds that must complete first
- `steps` (required): Ordered list of step objects
- `parameters`: Parameters applicable to all steps
- `successActions`: Actions on step success
- `failureActions`: Actions on step failure
- `outputs`: Workflow-level output mappings

#### 4. Step Object
Represents a single API call or workflow invocation.

**Fields:**
- `stepId` (required): Unique step identifier
- `operationId`: References an OpenAPI operation by operationId
- `operationPath`: JSON Pointer to an operation in a source description
- `workflowId`: References another workflow (nested workflows)
- `parameters`: Parameters for this step
- `requestBody`: Request body for POST/PUT/PATCH operations
- `successCriteria`: Assertions to determine step success
- `onSuccess`: Actions to take on success
- `onFailure`: Actions to take on failure
- `outputs`: Output mappings from this step

**Mutual exclusivity:**
- `operationId`, `operationPath`, and `workflowId` are mutually exclusive
- A step calls either an OpenAPI operation OR another workflow

#### 5. Parameter Object
Describes parameters to pass to operations/workflows.

```yaml
name: username          # REQUIRED: Parameter name
in: query              # Location: path, query, header, cookie
value: $inputs.username # REQUIRED: Value (constant or runtime expression)
```

#### 6. Criterion Object
Used for assertions in `successCriteria`, `onSuccess.criteria`, `onFailure.criteria`.

**Condition types:**
- `simple`: Basic operators with runtime expressions
- `regex`: Regular expression matching
- `jsonpath`: JSONPath query expressions
- `xpath`: XPath query expressions

```yaml
# Simple example
condition: $statusCode == 200

# JSONPath example
context: $response.body
condition: $[?count(@.pets) > 0]
type: jsonpath
```

#### 7. Success/Failure Action Objects
Define workflow control flow on step success/failure.

**Success action types:**
- `end`: End workflow and return
- `goto`: Jump to another stepId or workflowId

**Failure action types:**
- `end`: End workflow and return
- `retry`: Retry current step (with retryAfter, retryLimit)
- `goto`: Jump to another stepId or workflowId

#### 8. Request Body Object
Describes request body content for operations.

```yaml
contentType: application/json
payload:
  petId: $inputs.pet_id
  quantity: 10
replacements:
  - target: /quantity
    value: $inputs.quantity
```

#### 9. Components Object
Holds reusable objects scoped to the Arazzo document:
- `inputs`: Reusable JSON Schema input definitions
- `parameters`: Reusable parameter definitions
- `successActions`: Reusable success action definitions
- `failureActions`: Reusable failure action definitions

---

## Runtime Expressions

Arazzo uses runtime expressions (prefixed with `$`) for dynamic value resolution.

### Expression Syntax

| Expression | Description |
|------------|-------------|
| `$url` | Request URL |
| `$method` | HTTP method |
| `$statusCode` | Response status code |
| `$request.header.{name}` | Request header value |
| `$request.query.{name}` | Query parameter value |
| `$request.path.{name}` | Path parameter value |
| `$request.body#{pointer}` | Request body (JSON Pointer) |
| `$response.header.{name}` | Response header value |
| `$response.body#{pointer}` | Response body (JSON Pointer) |
| `$inputs.{name}` | Workflow input value |
| `$outputs.{name}` | Workflow output value |
| `$steps.{stepId}.outputs.{name}` | Step output value |
| `$workflows.{workflowId}.outputs.{name}` | Nested workflow output |
| `$sourceDescriptions.{name}` | Source description reference |
| `$components.{name}` | Component reference |
| `$components.parameters.{name}` | Component parameter reference |

### Expression Embedding

Expressions can be embedded in strings using `{}` braces:

```yaml
value: "Bearer {$steps.login.outputs.token}"
```

---

## Validation Requirements

Based on the Arazzo 1.0.1 specification, the following validation requirements emerge for oas-verify:

### Structural Validation (MUST)

1. **Root object validation:**
   - `arazzo` field must be present and valid version string
   - `info` object must be present with required fields (title, version)
   - `sourceDescriptions` must have at least one entry
   - `workflows` must have at least one entry

2. **Source Description validation:**
   - `name` must be unique across all source descriptions
   - `url` must be a valid URI-reference (relative or absolute)
   - `type` must be "openapi" or "arazzo" (or omitted)

3. **Workflow validation:**
   - `workflowId` must be unique across all workflows
   - `workflowId` should match `[A-Za-z0-9_\-]+`
   - `dependsOn` workflowIds must exist
   - At least one step must be defined

4. **Step validation:**
   - `stepId` must be unique within the workflow
   - Exactly one of `operationId`, `operationPath`, or `workflowId` must be specified
   - `operationId` must reference an operation in source descriptions
   - `operationPath` must be a valid JSON Pointer to an operation
   - `workflowId` must reference a valid workflow
   - Parameters must have valid `name` and `in` values

5. **Parameter validation:**
   - `name` and `in` combination must be unique
   - `in` must be one of: path, query, header, cookie
   - `value` must be a valid runtime expression or literal

6. **Criterion validation:**
   - `condition` must be valid for the specified `type`
   - `context` must be provided if `type` is not "simple"
   - Operators must be valid for the expression type

7. **Action validation:**
   - `stepId` in goto actions must exist in current workflow
   - `workflowId` in goto actions must exist or be referenced
   - `retryAfter` and `retryLimit` must be non-negative

### Reference Resolution (MUST)

1. **Source description resolution:**
   - Resolve relative URLs against document location
   - Validate referenced documents exist (if local)
   - Handle remote references (if networking allowed)

2. **Cross-spec reference resolution:**
   - Resolve `operationId` references across multiple OpenAPI specs
   - Resolve `operationPath` JSON Pointers
   - Resolve workflow references in source descriptions

3. **Runtime expression evaluation:**
   - Validate expression syntax
   - Validate referenced paths exist (e.g., `$steps.foo.outputs.bar`)
   - Type checking for expression results

### Dependency Validation (MUST)

1. **Workflow dependency graph:**
   - Detect circular dependencies in `dependsOn`
   - Validate dependency order (topological sort)
   - Ensure all dependencies can be satisfied

2. **Step dependency validation:**
   - Validate step references in runtime expressions
   - Ensure outputs referenced are defined before use

### Schema Validation (SHOULD)

1. **Input/output schema validation:**
   - Validate `inputs` against JSON Schema 2020-12
   - Validate runtime expressions match expected types

2. **Request body validation:**
   - Validate `contentType` is supported
   - Validate `payload` structure
   - Validate `replacements` JSON Pointers

### Security Validation (SHOULD)

1. **Credential validation:**
   - Validate auth schemes referenced in parameters
   - Validate security scopes are defined

2. **URL validation:**
   - Warn on non-HTTPS URLs in source descriptions
   - Validate URL schemes

---

## Example Workflow

```yaml
arazzo: 1.0.1
info:
  title: Pet Purchase Workflow
  version: 1.0.0
  description: Purchase a pet through API calls

sourceDescriptions:
  - name: petstore
    url: https://api.example.com/openapi.yaml
    type: openapi

workflows:
  - workflowId: purchasePet
    summary: Search and purchase a pet
    inputs:
      type: object
      properties:
        username:
          type: string
        password:
          type: string
        petId:
          type: string
    steps:
      - stepId: login
        description: Authenticate user
        operationId: loginUser
        parameters:
          - name: username
            in: query
            value: $inputs.username
          - name: password
            in: query
            value: $inputs.password
        successCriteria:
          - condition: $statusCode == 200
        outputs:
          sessionToken: $response.body#.token

      - stepId: getPet
        description: Get pet details
        operationId: getPetById
        parameters:
          - name: petId
            in: path
            value: $inputs.petId
          - name: Authorization
            in: header
            value: "Bearer {$steps.login.outputs.sessionToken}"
        successCriteria:
          - condition: $statusCode == 200
        outputs:
          pet: $response.body

      - stepId: purchase
        description: Purchase the pet
        operationId: createOrder
        requestBody:
          contentType: application/json
          payload:
            petId: $inputs.petId
            quantity: 1
        parameters:
          - name: Authorization
            in: header
            value: "Bearer {$steps.login.outputs.sessionToken}"
        successCriteria:
          - condition: $statusCode == 201
        outputs:
          orderId: $response.body#.orderId

    outputs:
      orderId: $steps.purchase.outputs.orderId
      petDetails: $steps.getPet.outputs.pet
```

---

## Data Types

Arazzo uses JSON Schema Draft 2020-12 data types with additional formats:

| Type | Format | Description |
|------|--------|-------------|
| integer | int32 | Signed 32-bit integer |
| integer | int64 | Signed 64-bit integer (long) |
| number | float | Floating point number |
| number | double | Double precision floating point |
| string | password | Hint to UIs to obscure input |

---

## Specification Extensions

Arazzo supports extension fields prefixed with `x-`:

```yaml
workflows:
  - workflowId: example
    x-internal-id: "WF-12345"
    x-custom-metadata: {}
```

Reserved prefixes:
- `x-oai-`: OpenAPI Initiative uses
- `x-oas-`: OpenAPI Specification uses
- `x-arazzo`: Arazzo Specification uses

---

## MIME Types

Proposed media types for Arazzo documents:

1. **General**: `application/vnd.oai.workflows`
2. **JSON**: `application/vnd.oai.workflows+json`
3. **YAML**: `application/vnd.oai.workflows+yaml`

Optional parameter: `version=1.0.1`

---

## Security Considerations

1. **No built-in security**: Arazzo does not enforce security mechanisms
2. **TLS recommended**: HTTPS recommended for sensitive workflows
3. **Untrusted input**: Workflows may be from untrusted third parties
4. **Arbitrary operations**: Processing can cause safe/unsafe operations
5. **Consumer responsibility**: Implementer must ensure operations are safe

---

## Versioning

Arazzo uses `major.minor.patch` versioning:

- **major.minor**: Designates feature set (e.g., 1.0)
- **patch**: Addresses errors/clarifications (tooling should ignore)

Current version: **1.0.1** (2025-01-16 patch release)

---

## Implementation Recommendations for oas-verify

### Phase 5A: Parser and Model
1. Create serde-based Rust structs for all Arazzo objects
2. Support YAML and JSON parsing
3. Validate required fields and types
4. Implement unique ID checking (workflowId, stepId, source name)

### Phase 5B: Validation Engine
1. Implement source description loading and caching
2. Resolve operationId references across OpenAPI specs
3. Validate runtime expression syntax
4. Implement dependency graph validation
5. Detect circular dependencies

### Phase 5C: Multi-spec Support
1. Cross-spec $ref resolution
2. Version compatibility checking
3. Dependency graph visualization
4. Multi-spec Torture Suite runner

### Phase 5D: Workflow Execution
1. Mock server generation from OpenAPI specs
2. Workflow executor engine
3. Traffic capture and validation
4. Regression testing framework

### Rule Categories for Torture Suite

Suggested OAS31.WORKFLOW.* rules:

| Rule ID | Description | Level |
|---------|-------------|-------|
| OAS31.WORKFLOW.MISSING_WORKFLOW_ID | Workflow missing workflowId | MUST |
| OAS31.WORKFLOW.DUPLICATE_WORKFLOW_ID | Duplicate workflowId | MUST |
| OAS31.WORKFLOW.MISSING_STEP_ID | Step missing stepId | MUST |
| OAS31.WORKFLOW.DUPLICATE_STEP_ID | Duplicate stepId in workflow | MUST |
| OAS31.WORKFLOW.INVALID_OPERATION_REF | Invalid operationId/operationPath | MUST |
| OAS31.WORKFLOW.CIRCULAR_DEPENDENCY | Circular dependsOn reference | MUST |
| OAS31.WORKFLOW.INVALID_EXPRESSION | Invalid runtime expression syntax | MUST |
| OAS31.WORKFLOW.MISSING_OUTPUT | Runtime expression references undefined output | SHOULD |
| OAS31.WORKFLOW.UNRESOLVABLE_SOURCE | Source description URL cannot be resolved | SHOULD |
| OAS31.WORKFLOW.INVALID_CRITERION | Invalid criterion condition | SHOULD |

---

## References

1. [Arazzo Specification v1.0.1](https://spec.openapis.org/arazzo/latest.html) - Official specification
2. [OAI Arazzo Specification](https://www.openapis.org/arazzo-specification) - OAI homepage
3. [Arazzo GitHub Repository](https://github.com/OAI/Arazzo-Specification) - Source repository
4. [Swagger: Arazzo Deep Dive](https://swagger.io/blog/the-arazzo-specification-a-deep-dive/) - Comprehensive guide

---

**Next Task:** 16A.2 - Design Arazzo AST model (ADR)
