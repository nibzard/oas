# ADR-003: Mock Server and Workflow Execution Architecture

**Status:** Proposed
**Date:** 2026-01-07
**Context:** Phase 5 - Workflow/Tool Verification (Arazzo) - Enterprise Tier

## Problem Statement

We need to validate Arazzo workflows by executing them against realistic API endpoints. This requires:

1. **Mock server generation**: Automatically create HTTP mocks from OpenAPI specs
2. **State management**: Handle stateful workflows (create → read → update → delete)
3. **Workflow execution**: Execute Arazzo workflows and capture traffic
4. **Regression testing**: Detect breaking changes when specs evolve

## Decision: In-Process Mock Server with State Machine

### Chosen Approach

**Build an in-process HTTP mock server using hyper/tokio with pluggable state management**

### Rationale

| Factor | Decision | Why |
|--------|----------|-----|
| **Integration** | In-process with oas-verify | Shared validation engine; no IPC/RPC overhead |
| **Performance** | Async I/O (hyper/tokio) | Same stack as proxy; proven performance |
| **State management** | Pluggable state machine | Supports stateless, stateful, and replay modes |
| **Workflow execution** | Native Arazzo executor | Direct integration with Arazzo AST model |
| **Traffic capture** | Built-in recorder | Validates workflow steps against OpenAPI specs |
| **Testing** | Deterministic replay | Same workflow → same traffic → same violations |

### Rejected Alternatives

1. **External mock servers (Postman, Prism)**
   - ❌ Integration complexity (HTTP orchestration)
   - ❌ Limited state management for multi-step workflows
   - ❌ No direct Arazzo support

2. **Docker-based mock containers**
   - ❌ Heavy deployment overhead
   - ❌ Slow startup time
   - ❌ Complex state synchronization

3. **Cloud-hosted mocks**
   - ❌ Requires network (violates offline-by-default)
   - ❌ Privacy concerns for enterprise data
   - ❌ Latency for workflow execution

## Architecture Overview

### Components

```
┌─────────────────────────────────────────────────────────────────┐
│                    oas-verify Mock Server                       │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌──────────────┐      ┌──────────────┐      ┌──────────────┐ │
│  │   Mock       │─────>│   State      │─────>│  Recorder    │ │
│  │   Server     │      │   Machine    │      │              │ │
│  │  (hyper)     │      │              │      │              │ │
│  └──────────────┘      └──────────────┘      └──────────────┘ │
│         │                      │                     │         │
│         │                      │                     ▼         │
│         │                      │              ┌──────────────┐ │
│         │                      │              │  Traffic     │ │
│         │                      │              │  Validator   │ │
│         │                      │              └──────────────┘ │
│         ▼                      ▼                                   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │              OpenAPI Spec + Arazzo Workflow              │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### Data Flow

```
1. Load OpenAPI spec → generate mock endpoints
2. Load Arazzo workflow → parse execution plan
3. Start mock server → bind to port
4. Execute workflow steps → make HTTP requests
5. Mock server responds → apply state transitions
6. Recorder captures traffic → validate against spec
7. Report violations → workflow execution result
```

## Mock Server Design

### Endpoint Generation

```rust
pub struct MockServer {
    pub spec: OpenAPI,
    pub state: Arc<RwLock<StateMachine>>,
    pub config: MockServerConfig,
}

pub struct MockEndpoint {
    pub method: HttpMethod,
    pub path_pattern: String,  // /users/{id}
    pub operation: Operation,
    pub response_gen: ResponseGenerator,
}

pub enum ResponseGenerator {
    Static(Response),
    Example(Value),
    SchemaBased(Schema),
    Dynamic(Box<dyn Fn(&Request) -> Response + Send + Sync>),
}
```

### Response Strategies

| Strategy | Description | Use Case |
|----------|-------------|----------|
| **Static** | Fixed response from `example` field | Simple responses |
| **Schema-based** | Generate from JSON Schema | No example provided |
| **Dynamic** | Custom response function | Complex business logic |
| **Stateful** | Response depends on current state | CRUD workflows |

### State Machine

```rust
pub struct StateMachine {
    pub current: StateSnapshot,
    pub history: Vec<StateTransition>,
    pub config: StateConfig,
}

pub struct StateSnapshot {
    pub resources: HashMap<String, Value>,  // resource_id → resource state
    pub counters: HashMap<String, usize>,   // request counters
    pub sequences: HashMap<String, Vec<String>>,  // ordered sequences
}

pub enum StateTransition {
    Create { resource_id: String, value: Value },
    Update { resource_id: String, changes: Value },
    Delete { resource_id: String },
    Read { resource_id: String },
}

pub struct StateConfig {
    pub persistence: PersistenceMode,
    pub max_history: usize,
    pub reset_on_demand: bool,
}

pub enum PersistenceMode {
    InMemory,
    File { path: PathBuf },
}
```

### State Management Examples

#### CRUD Workflow (Pet Store)

```yaml
workflowId: createPetAndGet
steps:
  - stepId: createPet
    operationId: createPet
    requestBody:
      payload:
        name: Fluffy
        status: available
    # State transition: resources["pet-1"] = {name: "Fluffy", status: "available"}

  - stepId: getPet
    operationId: getPetById
    parameters:
      - name: petId
        value: "$steps.createPet.outputs.petId"
    # Mock server returns resources["pet-1"]
```

#### State Machine Execution

```
Initial State: {}
  ↓
POST /pets (createPet)
  → State: {"pet-1": {id: "1", name: "Fluffy"}}
  ↓
GET /pets/1 (getPetById)
  → Returns: {id: "1", name: "Fluffy"}
  ↓
PUT /pets/1 (updatePet)
  → State: {"pet-1": {id: "1", name: "Fluffy", status: "sold"}}
  ↓
DELETE /pets/1 (deletePet)
  → State: {}
```

## Workflow Executor

### Execution Engine

```rust
pub struct WorkflowExecutor {
    pub arazzo: ArazzoDescription,
    pub sources: SourceRegistry,
    pub client: HttpClient,
    pub recorder: TrafficRecorder,
    pub validator: TrafficValidator,
}

pub struct ExecutionContext {
    pub workflow_inputs: HashMap<String, Value>,
    pub step_outputs: HashMap<String, HashMap<String, Value>>,
    pub variables: HashMap<String, Value>,
    pub current_step: Option<String>,
}

pub struct ExecutionResult {
    pub status: ExecutionStatus,
    pub steps: Vec<StepResult>,
    pub traffic: Vec<RequestResponsePair>,
    pub violations: Vec<ValidationViolation>,
}

pub enum ExecutionStatus {
    Success,
    Failure { step_id: String, reason: String },
    PartialSuccess { completed: usize, total: usize },
}
```

### Expression Resolution

```rust
pub trait ExpressionResolver {
    fn resolve(&self, expr: &str, ctx: &ExecutionContext) -> Result<Value>;
}

pub struct RuntimeExpressionResolver {
    // Supports all Arazzo runtime expressions:
    // $inputs, $outputs, $steps, $request, $response, $url, $method, $statusCode
}
```

### Control Flow

```rust
pub enum ControlFlow {
    Continue,
    Goto { step_id: Option<String>, workflow_id: Option<String> },
    End,
    Retry { after: Duration, limit: usize },
}

pub fn execute_step(&mut self, step: &Step) -> Result<StepResult> {
    // 1. Resolve parameters (runtime expressions)
    // 2. Build request
    // 3. Execute HTTP request
    // 4. Evaluate success criteria
    // 5. Execute success/failure actions
    // 6. Update execution context
    // 7. Return step result
}
```

## Traffic Capture and Validation

### Traffic Recorder

```rust
pub struct TrafficRecorder {
    pub captures: Vec<RequestResponsePair>,
    pub config: RecordConfig,
}

pub struct RequestResponsePair {
    pub timestamp: DateTime<Utc>,
    pub request: CapturedRequest,
    pub response: CapturedResponse,
    pub step_id: Option<String>,
    pub workflow_id: String,
}

pub struct CapturedRequest {
    pub method: String,
    pub url: String,
    pub headers: HashMap<String, String>,
    pub body: Option<Value>,
}

pub struct CapturedResponse {
    pub status: u16,
    pub headers: HashMap<String, String>,
    pub body: Option<Value>,
}
```

### Traffic Validator

```rust
pub struct TrafficValidator {
    pub spec: OpenAPI,
    pub rules: ValidationRuleSet,
}

pub struct ValidationResult {
    pub pair: RequestResponsePair,
    pub request_violations: Vec<Violation>,
    pub response_violations: Vec<Violation>,
}

pub fn validate_traffic(&self, traffic: &[RequestResponsePair]) -> Vec<ValidationResult> {
    // For each request/response pair:
    // 1. Match request to OpenAPI operation
    // 2. Validate request (method, path, params, body)
    // 3. Validate response (status, headers, body)
    // 4. Return violations
}
```

## Regression Testing

### Baseline Management

```rust
pub struct BaselineStore {
    pub baselines: HashMap<String, WorkflowBaseline>,
    pub storage: BaselineStorage,
}

pub struct WorkflowBaseline {
    pub workflow_id: String,
    pub spec_version: String,
    pub traffic: Vec<RequestResponsePair>,
    pub captured_at: DateTime<Utc>,
}

pub enum BaselineStorage {
    Memory,
    File { dir: PathBuf },
    Git { repo: PathBuf },
}
```

### Regression Detection

```rust
pub struct RegressionDetector {
    pub baseline: WorkflowBaseline,
    pub current_traffic: Vec<RequestResponsePair>,
}

pub struct RegressionReport {
    pub workflow_id: String,
    pub breaking_changes: Vec<BreakingChange>,
    pub compatible_changes: Vec<CompatibleChange>,
}

pub enum BreakingChange {
    EndpointRemoved { method: String, path: String },
    RequiredParameterAdded { param: String },
    RequiredRequestPropertyAdded { property: String },
    ResponsePropertyRemoved { property: String },
    StatusCodeRemoved { status: u16 },
}

pub fn detect_regressions(&self) -> RegressionReport {
    // Compare baseline traffic with current traffic
    // Identify breaking changes (removed endpoints, new required fields, etc.)
    // Report compatible changes (optional fields added, etc.)
}
```

## CLI Interface

### Mock Server Command

```bash
# Start mock server from OpenAPI spec
oas-verify mock --spec openapi.yaml --port 8080

# Start with state persistence
oas-verify mock --spec openapi.yaml --port 8080 --state-file state.json

# Start with custom response strategy
oas-verify mock --spec openapi.yaml --port 8080 --response-strategy schema-based

# Start with CORS enabled
oas-verify mock --spec openapi.yaml --port 8080 --cors
```

### Workflow Execution Command

```bash
# Execute Arazzo workflow
oas-verify exec-workflow workflow.yaml --spec openapi.yaml

# Execute with custom inputs
oas-verify exec-workflow workflow.yaml --spec openapi.yaml --input '{"userId": "123"}'

# Execute and capture traffic
oas-verify exec-workflow workflow.yaml --spec openapi.yaml --capture traffic.json

# Execute and validate against spec
oas-verify exec-workflow workflow.yaml --spec openapi.yaml --validate

# Execute with baseline comparison
oas-verify exec-workflow workflow.yaml --spec openapi.yaml --baseline baseline.json
```

### Regression Testing Command

```bash
# Create baseline
oas-verify regression create-baseline workflow.yaml --spec openapi.yaml

# Compare against baseline
oas-verify regression compare workflow.yaml --spec openapi.yaml --baseline baseline.json

# Update baseline
oas-verify regression update-baseline workflow.yaml --spec openapi.yaml
```

## OSS vs. Enterprise Feature Boundary

### OSS Features (Always Available)

- Basic mock server (static responses)
- Stateless workflow execution
- Traffic capture (JSON format)
- Manual baseline comparison
- CLI commands only

### Enterprise Features (Licensed)

- Stateful mock servers (CRUD workflows)
- State persistence (file, database)
- Dynamic response generation
- Automated regression testing
- Baseline versioning (Git integration)
- Traffic diff visualization
- Performance metrics (latency, throughput)
- Web dashboard for workflow results
- CI/CD integration (GitHub Actions, Jenkins)
- Multi-environment testing (dev, staging, prod)

## Security Considerations

| Threat | Impact | Mitigation |
|--------|--------|------------|
| **SSRF via workflows** | Internal network scanning | Mock server only; no upstream calls |
| **State pollution** | Malicious workflow manipulation | State isolation per workflow |
| **Data exfiltration** | Sensitive data in logs | Redaction rules for capture |
| **DoS via infinite loops** | Resource exhaustion | Max step limit; timeout enforcement |
| **Baseline injection** | Malicious baseline files | Signature verification; sandboxing |

## Performance Considerations

| Metric | Target | Strategy |
|--------|--------|----------|
| Mock server startup | <100ms | Lazy endpoint generation |
| Response latency | <10ms p95 | In-memory state; minimal validation |
| Workflow execution | Real-time | Parallel step execution (where safe) |
| State transition | <1ms | HashMap-based state storage |
| Traffic capture | <1ms per pair | Buffering + batch writes |

## Integration with oas-verify

### Code Structure

```
oas-verify/
├── src/
│   ├── main.rs              # CLI entry point
│   ├── parse/               # EXISTING
│   ├── normalize/           # EXISTING
│   ├── rules/               # EXISTING
│   ├── report/              # EXISTING
│   └── mock/                # NEW: Mock server module
│       ├── mod.rs           # Mock module
│       ├── server.rs        # HTTP server (hyper)
│       ├── endpoint.rs      # Endpoint generation
│       ├── response.rs      # Response generation strategies
│       ├── state.rs         # State machine
│       ├── executor.rs      # Workflow executor
│       ├── recorder.rs      # Traffic capture
│       ├── validator.rs     # Traffic validation
│       └── regression.rs    # Regression testing
└── crates/
    └── oas-mock/            # NEW: Optional mock server crate
        ├── Cargo.toml
        └── src/
            ├── config.rs    # Mock server configuration
            └── storage.rs   # State/baseline storage
```

## Estimated Effort

### Task Breakdown

| Task | Owner | Effort | Dependencies |
|------|-------|--------|--------------|
| 16D.1 Architecture design (this ADR) | E4 | 1 day | None |
| 16D.2 Mock server generator | E4 | 3 days | This ADR |
| 16D.3 State machine implementation | E4 | 2 days | 16D.2 |
| 16D.4 Workflow executor | E5 | 3 days | This ADR |
| 16D.5 Traffic capture and validation | E5 | 2 days | 16D.4 |
| 16D.6 Regression testing | E5 | 2 days | 16D.5 |
| 16D.7 CLI integration | E5 | 1 day | 16D.2, 16D.4 |

**Total Phase 5D (Mock Server + Workflow Execution):** ~14 developer-days

## Open Questions

1. **Should mock server support WebSocket endpoints?**
   - Recommendation: Out of scope for Phase 5; document as passthrough

2. **Should state be shared across workflow executions?**
   - Recommendation: No; isolate per execution for determinism

3. **Should we support parallel step execution?**
   - Recommendation: Yes, for independent steps (dependsOn analysis)

4. **Should baseline files be version-controlled?**
   - Recommendation: Yes; Git integration for enterprise tier

## References

- [ADR-001: Proxy Architecture](./ADR-001-proxy-architecture.md) - HTTP server design patterns
- [ADR-002: Arazzo AST Model](./ADR-002-arazzo-ast-model.md) - Arazzo data structures
- [ARAZZO-RESEARCH.md](./ARAZZO-RESEARCH.md) - Arazzo specification details
- [oas-verify SPEC.md](../SPEC.md) - Project specification

## Appendix: Example Workflow Execution

### Arazzo Workflow

```yaml
arazzo: 1.0.1
info:
  title: Pet Store CRUD
  version: 1.0.0

sourceDescriptions:
  - name: petStore
    url: openapi.yaml
    type: openapi

workflows:
  - workflowId: createReadUpdateDelete
    inputs:
      type: object
      properties:
        petName:
          type: string
    steps:
      - stepId: createPet
        operationId: createPet
        requestBody:
          payload:
            name: $inputs.petName
            status: available
        outputs:
          petId: $response.body#/id

      - stepId: getPet
        operationId: getPetById
        parameters:
          - name: petId
            in: path
            value: $steps.createPet.outputs.petId
        successCriteria:
          - condition: $statusCode == 200

      - stepId: updatePet
        operationId: updatePet
        parameters:
          - name: petId
            in: path
            value: $steps.createPet.outputs.petId
        requestBody:
          payload:
            name: $inputs.petName
            status: sold
        successCriteria:
          - condition: $statusCode == 200

      - stepId: deletePet
        operationId: deletePet
        parameters:
          - name: petId
            in: path
            value: $steps.createPet.outputs.petId
        successCriteria:
          - condition: $statusCode == 204
```

### Execution Trace

```
[START] Workflow: createReadUpdateDelete
  Input: {petName: "Fluffy"}

[STEP 1] createPet
  → POST http://localhost:8080/pets
  → Request: {name: "Fluffy", status: "available"}
  ← Response: {id: "pet-1", name: "Fluffy", status: "available"}
  ✓ Status: 200 (expected)
  ✓ Success criteria met
  → Output: petId = "pet-1"
  → State: {"pet-1": {id: "pet-1", name: "Fluffy", status: "available"}}

[STEP 2] getPet
  → GET http://localhost:8080/pets/pet-1
  ← Response: {id: "pet-1", name: "Fluffy", status: "available"}
  ✓ Status: 200 (expected)
  ✓ Success criteria met ($statusCode == 200)
  → State unchanged

[STEP 3] updatePet
  → PUT http://localhost:8080/pets/pet-1
  → Request: {name: "Fluffy", status: "sold"}
  ← Response: {id: "pet-1", name: "Fluffy", status: "sold"}
  ✓ Status: 200 (expected)
  ✓ Success criteria met ($statusCode == 200)
  → State: {"pet-1": {id: "pet-1", name: "Fluffy", status: "sold"}}

[STEP 4] deletePet
  → DELETE http://localhost:8080/pets/pet-1
  ← Response: (empty body)
  ✓ Status: 204 (expected)
  ✓ Success criteria met ($statusCode == 204)
  → State: {}

[END] Workflow: SUCCESS
  Traffic captured: 4 request/response pairs
  Validation violations: 0
  Baseline updated: workflow-baseline.json
```

---

**Next Steps:**
1. Review and approve this ADR
2. Implement mock server generator (16D.2)
3. Implement state machine (16D.3)
4. Implement workflow executor (16D.4)
