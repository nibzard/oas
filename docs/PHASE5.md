# Phase 5: Workflow/Tool Verification (Arazzo)

**Version:** 0.1.0
**Status:** Design Complete, OSS Implementation Complete, Enterprise Features Pending
**Date:** 2026-01-07

## Overview

Phase 5 extends oas-verify beyond single-spec validation to **API workflow validation** using the Arazzo specification. This enables validation of multi-step API interactions, cross-spec dependencies, and workflow execution testing.

### What's New in Phase 5

| Feature | Tier | Description |
|---------|------|-------------|
| **Arazzo 1.0.1 Parsing** | OSS | Parse workflow descriptions with YAML/JSON support |
| **Multi-Spec Validation** | OSS | Validate cross-spec $ref resolution and dependencies |
| **Workflow Structure Validation** | OSS | Verify required fields, step IDs, dependencies |
| **Step-to-Operation Mapping** | OSS | Validate workflow steps reference valid OpenAPI operations |
| **Parameter Mapping Validation** | OSS | Ensure workflow parameters map correctly to operation parameters |
| **Auth Flow Validation** | OSS | Verify security schemes and scopes match across workflows |
| **Version Compatibility Checker** | OSS | Detect OAS version mismatches across referenced specs |
| **Cross-Spec Dependency Graph** | OSS | Visualize and analyze dependencies between specs |
| **Circular Dependency Detection** | OSS | Identify and report circular $ref chains |
| **Multi-Spec Torture Suite** | OSS | Run test suites across all specs in dependency order |
| **Mock Server Generation** | Enterprise | Generate HTTP mocks from OpenAPI specs |
| **Workflow Execution Testing** | Enterprise | Execute workflows against mock servers |
| **Workflow Regression Testing** | Enterprise | Detect breaking changes when specs evolve |

### Key Principles

- **Multi-spec by design**: Workflows can reference multiple OpenAPI specs
- **Dependency-aware**: Understands and validates cross-spec relationships
- **Offline-first**: All validation works without network (with remote $ref allowlist)
- **Standards-compliant**: Implements Arazzo 1.0.1 specification exactly
- **Deterministic**: Same workflow produces identical validation results

## Table of Contents

1. [Arazzo Concepts](#1-arazzo-concepts)
2. [Multi-Spec Validation](#2-multi-spec-validation)
3. [Workflow Authoring](#3-workflow-authoring)
4. [Dependency Management](#4-dependency-management)
5. [Cross-Spec References](#5-cross-spec-references)
6. [Version Compatibility](#6-version-compatibility)
7. [CI/CD Integration](#7-cicd-integration)
8. [Enterprise Features](#8-enterprise-features)

---

## 1. Arazzo Concepts

### 1.1 What is Arazzo?

**Arazzo** is an OpenAPI Initiative specification that provides a language-agnostic mechanism for defining API workflows as sequences of calls with dependencies.

**Key Capabilities:**
- Define ordered sequences of API calls
- Express dependencies between calls
- Reference multiple OpenAPI specs
- Document complex multi-step interactions
- Enable automated workflow testing

### 1.2 Arazzo Document Structure

```yaml
arazzo: "1.0.1"
info:
  title: "Pet Store Workflow"
  version: "1.0.0"
  description: "Complete pet adoption workflow"

sourceDescriptions:
  - name: petStoreApi
    url: ./openapi.yaml
    type: openapi

workflows:
  - workflowId: adoptPet
    summary: "Adopt a pet"
    parameters:
      - name: petId
        in: query
        value: 12345
    steps:
      - stepId: getPet
        operationId: getPetById
        parameters:
          - name: petId
            in: path
            value: $inputs.petId

      - stepId: createAdoption
        dependsOn: [getPet]
        operationId: createAdoption
        requestBody:
          payload:
            petId: $steps.getPet.response.body#/id
```

### 1.3 Key Arazzo Objects

#### Workflow Object
Defines a sequence of API calls to achieve an objective.

**Required Fields:**
- `workflowId`: Unique identifier
- `steps`: Ordered list of step objects

**Optional Fields:**
- `summary`: Short description
- `description`: Detailed description
- `parameters`: Parameters applicable to all steps
- `dependsOn`: Workflow dependencies
- `inputs`: JSON Schema for workflow input
- `successActions`/`failureActions`: Control flow actions
- `outputs`: Workflow-level output mappings

#### Step Object
Represents a single API call or workflow invocation.

**Required Fields:**
- `stepId`: Unique identifier within workflow
- `operationTarget`: One of `operationId`, `operationPath`, or `workflowId`

**Optional Fields:**
- `dependsOn`: List of step IDs this step depends on
- `description`: Step documentation
- `parameters`: Step-level parameters
- `requestBody`: Request body for POST/PUT/PATCH
- `successCriteria`: Expected response conditions
- `onSuccess`/`onFailure`: Control flow actions
- `outputs`: Step-level output mappings

#### Source Description Object
References to external OpenAPI specs or Arazzo workflows.

```yaml
sourceDescriptions:
  - name: petStoreApi
    url: ./openapi.yaml
    type: openapi
  - name: userWorkflow
    url: ./user-workflow.yaml
    type: arazzo
```

### 1.4 Runtime Expressions

Arazzo uses runtime expressions to reference data from workflow inputs, step outputs, and request/response data.

**Expression Syntax:**
```yaml
# Workflow input
$inputs.petId

# Step response body
$steps.getPet.response.body#/id

# Step response header
$steps.getPet.response.headers#/X-Request-ID

# Request body from previous step
$steps.createPet.request.body#/name

# Current request attributes
$request.method
$request.path
$request.query#/petId
```

### 1.5 Validation Rules

oas-verify validates Arazzo workflows against these rules:

| Rule ID | Description | Level |
|---------|-------------|-------|
| `OAS31.WORKFLOW.MISSING_REQUIRED_FIELD` | Required field missing | ERROR |
| `OAS31.WORKFLOW.DUPLICATE_STEP_ID` | Duplicate step ID in workflow | ERROR |
| `OAS31.WORKFLOW.CIRCULAR_DEPENDENCY` | Circular step dependencies | ERROR |
| `OAS31.WORKFLOW.INVALID_DEPENDENCY` | dependsOn references non-existent step | ERROR |
| `OAS31.WORKFLOW.STEP_OPERATION_NOT_FOUND` | operationId not found in spec | ERROR |
| `OAS31.WORKFLOW.PARAMETER_NOT_MAPPED` | Workflow parameter not mapped to operation | WARN |
| `OAS31.WORKFLOW.MISSING_REQUIRED_PARAMETER` | Required operation parameter not provided | ERROR |
| `OAS31.WORKFLOW.AUTH_SCHEME_MISMATCH` | Security scheme mismatch | ERROR |
| `OAS31.WORKFLOW.INVALID_SCOPE` | OAuth2 scope not defined in scheme | ERROR |

---

## 2. Multi-Spec Validation

### 2.1 Why Multi-Spec Validation?

Modern API ecosystems often have:
- **Microservices** split across multiple specs
- **Shared components** referenced via $ref
- **Version dependencies** between specs
- **Cross-spec workflows** in Arazzo

Multi-spec validation ensures all these relationships are correct.

### 2.2 Dependency Graph

oas-verify builds a dependency graph showing relationships between specs:

```bash
oas-verify deps --format dot openapi.yaml
```

**Output (DOT format):**
```dot
digraph dependencies {
    "main.yaml" -> "shared/types.yaml";
    "main.yaml" -> "common/responses.yaml";
    "shared/types.yaml" -> "external.yaml";
}
```

**Output (Mermaid format):**
```bash
oas-verify deps --format mermaid openapi.yaml
```

```mermaid
graph TD
    main.yaml[main.yaml] --> shared/types.yaml
    main.yaml --> common/responses.yaml
    shared/types.yaml --> external.yaml
```

### 2.3 Version Compatibility

oas-verify detects version compatibility issues across referenced specs:

```bash
oas-verify verify --multi-spec openapi.yaml
```

**Detected Issues:**
- **OAS 3.0 spec referencing OAS 3.1 features** (webhooks, schema dialect)
- **Schema dialect mismatches** (Draft 2020-12 vs Draft 7)
- **Component type incompatibilities** (pathItems added in OAS 3.1)

### 2.4 Circular Dependency Detection

Circular dependencies are detected and reported with refactoring suggestions:

```bash
oas-verify deps --check-circles main.yaml
```

**Output:**
```
Circular dependencies detected:

Cycle 1: spec-a.yaml → spec-b.yaml → spec-a.yaml
  Reference types: schema, schema

Refactoring suggestions:
  1. Extract shared components to a common spec
  2. Inline components instead of using $ref
  3. Use schema composition (allOf/anyOf/oneOf)
```

### 2.5 Multi-Spec Torture Suite

Run the Torture Suite across all specs in dependency order:

```bash
oas-verify suite-multi \
  --main openapi.yaml \
  --suite-path ../oas-torture-suite \
  --include-deps
```

**Features:**
- Validates specs in topological order
- Aggregates results across all specs
- Gracefully handles missing dependencies
- Continues on errors with `--continue-on-error`

---

## 3. Workflow Authoring

### 3.1 Creating a Workflow

**Step 1: Define your OpenAPI spec**

```yaml
# openapi.yaml
openapi: 3.1.0
info:
  title: Pet Store API
  version: 1.0.0
paths:
  /pets:
    get:
      operationId: listPets
      responses:
        '200':
          description: List of pets
```

**Step 2: Create Arazzo workflow**

```yaml
# workflow.yaml
arazzo: "1.0.1"
info:
  title: Pet Store Workflow
  version: 1.0.0

sourceDescriptions:
  - name: petStoreApi
    url: ./openapi.yaml
    type: openapi

workflows:
  - workflowId: listAllPets
    summary: "List all available pets"
    steps:
      - stepId: getPets
        operationId: listPets
```

**Step 3: Validate the workflow**

```bash
oas-verify parse-arazzo workflow.yaml
```

### 3.2 Multi-Step Workflows

```yaml
workflows:
  - workflowId: adoptPet
    parameters:
      - name: petId
        in: header
        value: $inputs.petId
      - name: adopterName
        in: header
        value: $inputs.adopterName

    steps:
      - stepId: getPet
        operationId: getPetById
        parameters:
          - name: petId
            in: path
            value: $inputs.petId

      - stepId: checkAvailability
        dependsOn: [getPet]
        operationId: checkPetAvailability
        successCriteria:
          - condition: $statusCode == 200
            context: $steps.checkAvailability.response.body#/available == true

      - stepId: createAdoption
        dependsOn: [checkAvailability]
        operationId: createAdoption
        requestBody:
          payload:
            petId: $steps.getPet.response.body#/id
            adopterName: $inputs.adopterName
```

### 3.3 Cross-Spec Workflows

Reference multiple OpenAPI specs in a single workflow:

```yaml
sourceDescriptions:
  - name: petStoreApi
    url: ./petstore.yaml
    type: openapi
  - name: userApi
    url: ./user-api.yaml
    type: openapi

workflows:
  - workflowId: adoptPetWithUser
    steps:
      - stepId: getUser
        operationId: getUserById
        source: userApi  # References userApi spec

      - stepId: getPet
        operationId: getPetById
        source: petStoreApi  # References petStoreApi spec

      - stepId: createAdoption
        operationId: createAdoption
        source: petStoreApi
```

### 3.4 Workflow Dependencies

Workflows can depend on other workflows:

```yaml
workflows:
  - workflowId: authenticateUser
    steps:
      - stepId: login
        operationId: login

  - workflowId: purchasePet
    dependsOn: [authenticateUser]
    steps:
      - stepId: getPet
        operationId: getPetById
```

### 3.5 Error Handling

Define failure actions and success criteria:

```yaml
steps:
  - stepId: getPet
    operationId: getPetById
    successCriteria:
      - condition: $statusCode == 200
    onFailure:
      - type: goto
        stepId: handleNotFound

  - stepId: handleNotFound
    operationId: createErrorLog
```

---

## 4. Dependency Management

### 4.1 Organizing Multi-Spec Projects

**Recommended Structure:**
```
api-project/
├── specs/
│   ├── main.yaml          # Main API spec
│   ├── common/            # Shared components
│   │   ├── types.yaml
│   │   └── responses.yaml
│   └── services/          # Microservice specs
│       ├── users.yaml
│       └── pets.yaml
├── workflows/
│   ├── user-onboarding.yaml
│   └── pet-adoption.yaml
└── oas-verify.conf.yaml   # Multi-spec config
```

### 4.2 Local References

Use relative paths for local $ref:

```yaml
# main.yaml
components:
  schemas:
    Pet:
      $ref: ./common/types.yaml#/components/schemas/Pet
```

### 4.3 Remote References

Remote $ref is blocked by default (offline-first). Use with allowlist:

```bash
oas-verify verify \
  --allow-remote-ref "https://example.com/**" \
  main.yaml
```

### 4.4 Dependency Visualization

Generate dependency graph:

```bash
# DOT format for Graphviz
oas-verify deps --format dot main.yaml > deps.dot
dot -Tpng deps.dot -o deps.png

# Mermaid format for Markdown
oas-verify deps --format mermaid main.yaml
```

### 4.5 Orphan Detection

Find specs/workflows with no dependencies:

```bash
oas-verify deps main.yaml
```

**Output:**
```
Dependency Graph:
  main.yaml (3 dependencies, 0 dependents)
  ├── common/types.yaml (1 dependency, 2 dependents)
  ├── common/responses.yaml (0 dependencies, 1 dependent)
  └── services/users.yaml (0 dependencies, 1 dependent)

Orphans (no dependencies):
  common/responses.yaml
  services/users.yaml
```

---

## 5. Cross-Spec References

### 5.1 Cross-Spec $ref Resolution

oas-verify resolves $refs across multiple OpenAPI specs:

```yaml
# main.yaml
paths:
  /users/{userId}:
    get:
      requestBody:
        content:
          application/json:
            schema:
              $ref: ./common/types.yaml#/components/schemas/User
```

**Validation:**
- Checks referenced file exists
- Validates JSON Pointer resolves to valid node
- Detects circular references across specs
- Caches resolved refs for performance

### 5.2 Arazzo Source Resolution

Arazzo workflows can reference multiple sources:

```yaml
sourceDescriptions:
  - name: mainApi
    url: ./main.yaml
    type: openapi
  - name: commonTypes
    url: ./common/types.yaml
    type: openapi
  - name: authWorkflow
    url: ./workflows/auth.yaml
    type: arazzo
```

**Validation:**
- Loads all source descriptions
- Validates URLs exist (relative/absolute)
- Detects circular source dependencies
- Supports both OpenAPI and Arazzo sources

### 5.3 Step-to-Operation Mapping

Validate workflow steps map to valid operations:

```yaml
steps:
  - stepId: getUser
    operationId: getUserById  # Must exist in source spec
```

**Validation checks:**
- `operationId` exists in source spec
- `operationPath` is valid path in source spec
- `workflowId` exists in Arazzo source
- Parameters match operation requirements

### 5.4 Parameter Mapping

Workflow parameters must map correctly to operation parameters:

```yaml
steps:
  - stepId: getUser
    operationId: getUserById
    parameters:
      - name: userId  # Must match operation parameter name
        in: path      # Must match operation parameter location
        value: $inputs.userId
```

**Validation rules:**
- Required parameters must be provided
- Parameter location must match (path/query/header)
- Parameter types should be compatible
- Unmapped parameters trigger warnings

---

## 6. Version Compatibility

### 6.1 OAS Version Detection

oas-verify auto-detects OAS version:

```bash
oas-verify verify openapi.yaml
# Auto-detects: 3.0.0, 3.1.0, or 3.2.0
```

**Explicit version:**
```bash
oas-verify verify --oas-version 3.1 openapi.yaml
```

### 6.2 Cross-Version Compatibility

Detect incompatibilities when specs reference each other:

**Issue: OAS 3.0 spec referencing OAS 3.1 feature**

```yaml
# spec-30.yaml (OpenAPI 3.0.0)
paths:
  $ref: ./spec-31.yaml#/paths  # OAS 3.1 webhooks not supported in OAS 3.0
```

**Detection:**
```
Error: OAS31.MULTISPEC.INCOMPATIBLE_VERSION
  Spec A (3.0.0) references spec B (3.1.0)
  Feature 'webhooks' not available in OAS 3.0
```

### 6.3 Schema Dialect Compatibility

Different OAS versions use different JSON Schema drafts:

| OAS Version | JSON Schema Draft |
|-------------|-------------------|
| 3.0 | Draft 5 |
| 3.1 | Draft 2020-12 |
| 3.2 | Draft 2020-12 |

**Detection:**
```bash
oas-verify verify --multi-spec main.yaml
```

**Issue:**
```
Warning: OAS31.MULTISPEC.SCHEMA_DIALECT_MISMATCH
  Spec A uses Draft 7 schema
  Referenced in OAS 3.1 spec (expects Draft 2020-12)
```

### 6.4 Component Type Compatibility

Component types added in different versions:

| Component | OAS 3.0 | OAS 3.1 | OAS 3.2 |
|-----------|---------|---------|---------|
| schemas | ✅ | ✅ | ✅ |
| responses | ✅ | ✅ | ✅ |
| parameters | ✅ | ✅ | ✅ |
| pathItems | ❌ | ✅ | ✅ |

**Detection:**
```
Error: OAS31.MULTISPEC.INCOMPATIBLE_VERSION
  pathItems component referenced from OAS 3.0 spec
  Component type not available in OAS 3.0
```

---

## 7. CI/CD Integration

### 7.1 Validating Arazzo Workflows

**GitHub Actions:**
```yaml
name: Validate Arazzo Workflows

on: [push, pull_request]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3

      - name: Install oas-verify
        run: |
          cargo install --path oas-verify

      - name: Validate workflows
        run: |
          for workflow in workflows/*.yaml; do
            oas-verify parse-arazzo "$workflow"
          done
```

### 7.2 Multi-Spec Validation

**GitHub Actions:**
```yaml
name: Multi-Spec Validation

on: [push, pull_request]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3

      - name: Install oas-verify
        run: cargo install --path oas-verify

      - name: Check for circular dependencies
        run: |
          oas-verify deps --check-circles specs/main.yaml

      - name: Validate all specs in dependency order
        run: |
          oas-verify suite-multi \
            --main specs/main.yaml \
            --suite-path oas-torture-suite \
            --include-deps
```

### 7.3 Dependency Graph Monitoring

Track dependency graph changes:

```bash
# Generate dependency graph
oas-verify deps --format dot specs/main.yaml > deps.dot

# Commit to repository
git add deps.dot
git commit -m "Update dependency graph"
```

**GitHub Actions:**
```yaml
- name: Check for dependency changes
  run: |
    git diff --exit-code deps.dot || echo "Dependency graph changed!"
```

### 7.4 Pre-commit Hooks

Validate workflows before committing:

```bash
# .git/hooks/pre-commit
#!/bin/bash
for workflow in $(git diff --cached --name-only | grep 'workflows/.*\.yaml$'); do
  if ! oas-verify parse-arazzo "$workflow"; then
    echo "Arazzo validation failed for: $workflow"
    exit 1
  fi
done
```

**Install via oas-verify:**
```bash
oas-verify install-hook --pattern "workflows/*.yaml"
```

---

## 8. Enterprise Features

The following features are part of the Enterprise tier (not yet implemented in OSS):

### 8.1 Mock Server Generation

Generate HTTP mocks from OpenAPI specs:

```bash
# OSS: Basic spec validation
oas-verify verify openapi.yaml

# Enterprise: Generate mock server
oas-verify mock --spec openapi.yaml --port 8080
# Serves mock endpoints with example data
```

**Planned Features:**
- Example data generation from schemas
- Dynamic response based on parameters
- Stateful mock sessions
- Recording and replay

### 8.2 Workflow Execution Testing

Execute Arazzo workflows against mock servers:

```bash
# Enterprise: Execute workflow
oas-verify exec-workflow workflow.yaml \
  --mock-port 8080 \
  --report execution-report.json
```

**Planned Features:**
- Step-by-step execution
- Runtime expression evaluation
- Success/failure criteria validation
- Traffic capture and validation

### 8.3 Workflow Regression Testing

Detect breaking changes when specs evolve:

```bash
# Enterprise: Regression testing
oas-verify workflow-regression \
  --baseline baseline-execution.json \
  --current workflow.yaml \
  --report regression-report.json
```

**Planned Features:**
- Baseline execution storage
- Breaking change detection
- Semantic diff of workflow behavior
- Automated test generation

### 8.4 Multi-Environment Tracking

Compare workflows across environments:

```bash
# Enterprise: Multi-env testing
oas-verify workflow-compare \
  --env dev:workflow-dev.yaml \
  --env staging:workflow-staging.yaml \
  --env prod:workflow-prod.yaml
```

**Planned Features:**
- Environment-specific configuration
- Drift detection between environments
- Staging→prod regression detection
- Performance metrics comparison

---

## Appendices

### A. Arazzo Specification References

- [Arazzo 1.0.1 Specification](https://spec.openapis.org/oas/arazzo/latest.html)
- [Arazzo GitHub Repository](https://github.com/OAI/arazzo-spec)
- [OAI Arazzo Documentation](https://www.openapis.org/arazzo-specification)

### B. Related Documentation

- [ARAZZO-RESEARCH.md](./ARAZZO-RESEARCH.md) - Detailed Arazzo research
- [ADR-002-arazzo-ast-model.md](./ADR-002-arazzo-ast-model.md) - AST model design
- [PHASE3.md](./PHASE3.md) - Attestations and enterprise features
- [PHASE4.md](./PHASE4.md) - Runtime conformance and drift detection

### C. CLI Reference

**Arazzo Parsing:**
```bash
oas-verify parse-arazzo workflow.yaml
oas-verify parse-arazzo workflow.yaml --format json
```

**Multi-Spec Validation:**
```bash
oas-verify verify --multi-spec openapi.yaml
oas-verify deps --format dot openapi.yaml
oas-verify deps --check-circles openapi.yaml
```

**Torture Suite:**
```bash
oas-verify suite-multi \
  --main openapi.yaml \
  --suite-path ../oas-torture-suite \
  --include-deps \
  --continue-on-error
```

### D. Migration Guide

**From single-spec to multi-spec:**

1. Identify shared components
2. Extract to separate spec files
3. Update $ref paths to use relative paths
4. Run `oas-verify deps` to visualize dependencies
5. Validate with `oas-verify verify --multi-spec`

**Adding workflow validation:**

1. Create Arazzo workflow file
2. Define source descriptions
3. Add workflow steps with operation mappings
4. Validate with `oas-verify parse-arazzo`
5. Add to CI/CD pipeline

### E. Troubleshooting

**Common Issues:**

| Issue | Cause | Solution |
|-------|-------|----------|
| "Source not found" | Invalid source URL | Check relative/absolute path |
| "Operation not found" | operationId doesn't exist | Verify operation exists in source |
| "Circular dependency" | $ref cycles | Refactor to break cycle |
| "Version mismatch" | Cross-version incompatibility | Use compatible OAS versions |
| "Parameter not mapped" | Missing parameter | Add parameter mapping to step |

**Debug Mode:**
```bash
RUST_LOG=debug oas-verify parse-arazzo workflow.yaml
```

---

**Status: Phase 5 OSS implementation complete. Enterprise features planned for future release.**

**Next Steps:** See [ROADMAP.md](../ROADMAP.md) for Phase 5 release planning and Enterprise tier timeline.
