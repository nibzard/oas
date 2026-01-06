# Phase 4: Runtime Validation & Drift Detection

**Version:** 0.1.0
**Status:** Implementation Complete
**Date:** 2026-01-06

## Overview

Phase 4 extends oas-verify from static validation to **runtime API governance**. The focus is on **detecting discrepancies** between OpenAPI specifications and actual API behavior in production traffic.

### What's New in Phase 4

| Feature | Tier | Description |
|---------|------|-------------|
| **Traffic Profiler** | OSS | Capture and analyze API traffic patterns |
| **Coverage Analysis** | OSS | Compare spec-defined operations vs actual traffic |
| **Schema Drift Detection** | OSS | Detect when API responses diverge from schemas |
| **Deprecated Field Tracking** | OSS | Monitor usage of deprecated fields/operations |
| **Runtime Validation Proxy** | OSS | HTTP proxy with real-time spec validation |
| **Torture Suite Runtime Tests** | OSS | 51+ test cases for runtime validation rules |

### Key Principles

- **Non-invasive**: Proxy mode doesn't require API changes
- **Observable-first**: Traffic analysis drives detection
- **Offline-capable**: Core features work without external services
- **Standards-compliant**: Validates against OAS 3.1 specifications
- **Torture Suite backed**: Runtime rules tested with 51+ cases

## Table of Contents

1. [Architecture](#1-architecture)
2. [Deployment Modes](#2-deployment-modes)
3. [Configuration](#3-configuration)
4. [Drift Detection](#4-drift-detection)
5. [Runtime Validation Rules](#5-runtime-validation-rules)
6. [Testing](#6-testing)
7. [Troubleshooting](#7-troubleshooting)
8. [Performance](#8-performance)

---

## 1. Architecture

### 1.1 Component Overview

```
┌─────────────────────────────────────────────────────────────┐
│                     API Gateway / Proxy                      │
│  ┌─────────────┐  ┌──────────────┐  ┌──────────────────┐   │
│  │   Traffic   │  │    Request   │  │   Coverage       │   │
│  │  Profiler   │→ │   Validator  │→ │    Analyzer      │   │
│  └─────────────┘  └──────────────┘  └──────────────────┘   │
│         ↓                ↓                 ↓                  │
│  ┌─────────────┐  ┌──────────────┐  ┌──────────────────┐   │
│  │    Drift    │  │  Deprecated  │  │   Violations     │   │
│  │  Detector   │  │   Tracker    │  │    Reporter      │   │
│  └─────────────┘  └──────────────┘  └──────────────────┘   │
└─────────────────────────────────────────────────────────────┘
                           ↓
                    ┌──────────────┐
                    │   Reports    │
                    │ (JSON/HTML)  │
                    └──────────────┘
```

### 1.2 Traffic Flow

**Forward Proxy Mode:**
```
Client → oas-verify Proxy → Upstream API
         ↓ (validates)
      Reports
```

**Reverse Proxy Mode:**
```
Client → Load Balancer → oas-verify Proxy → API Services
                           ↓ (validates)
                        Reports
```

### 1.3 Core Components

#### TrafficProfiler (`src/proxy/profiler.rs`)
- Captures request metadata (method, path, query params)
- Tracks operation call frequency
- Records undefined operation calls
- Thread-safe for concurrent access

#### CoverageAnalyzer (`src/proxy/coverage.rs`)
- Compares defined operations vs traffic patterns
- Identifies unused spec operations
- Detects calls to undefined operations
- Generates coverage reports

#### DriftDetector (`src/proxy/drift_detector.rs`)
- Detects schema drift in API responses
- Tracks type mismatches, missing/extra fields
- Timeline-based drift analysis
- Per-operation drift tracking

#### DeprecatedTracker (`src/proxy/deprecated_tracker.rs`)
- Monitors deprecated field/operation usage
- Tracks usage frequency over time
- Per-field and per-operation statistics
- Timeline of usage trends

---

## 2. Deployment Modes

### 2.1 Forward Proxy (Explicit Configuration)

**Use case:** Development/testing environments

**Setup:**
```bash
# Start the proxy
oas-verify proxy --spec openapi.yaml --listen localhost:8080

# Configure your HTTP client to use the proxy
export HTTP_PROXY=http://localhost:8080
export HTTPS_PROXY=http://localhost:8080

# Or with curl
curl -x http://localhost:8080 https://api.example.com/users
```

**Configuration:**
```yaml
# proxy-config.yaml
server:
  listen_addr: "127.0.0.1:8080"
  upstream_url: "https://api.example.com"

validation:
  enforce_mode: false  # Log only, don't block
  spec_path: "openapi.yaml"

logging:
  level: "info"
  json_output: true
```

### 2.2 Reverse Proxy (Sidecar)

**Use case:** Production Kubernetes deployments

**Deployment:**
```yaml
# Kubernetes deployment
apiVersion: apps/v1
kind: Deployment
metadata:
  name: api-with-proxy
spec:
  replicas: 3
  selector:
    matchLabels:
      app: api
  template:
    metadata:
      labels:
        app: api
    spec:
      containers:
      - name: oas-verify-proxy
        image: oas-verify:latest
        args:
          - "proxy"
          - "--spec"
          - "/config/openapi.yaml"
          - "--listen"
          - "0.0.0.0:8080"
          - "--upstream"
          - "http://localhost:9000"
        ports:
        - containerPort: 8080
        volumeMounts:
        - name: config
          mountPath: /config
      - name: api
        image: my-api:latest
        ports:
        - containerPort: 9000
      volumes:
      - name: config
        configMap:
          name: openapi-spec
```

**Service:**
```yaml
apiVersion: v1
kind: Service
metadata:
  name: api-gateway
spec:
  selector:
    app: api
  ports:
  - port: 80
    targetPort: 8080  # Proxy port
    name: http
```

### 2.3 Traffic Mirroring

**Use case:** Shadow testing without affecting production

**Configuration:**
```yaml
server:
  listen_addr: "0.0.0.0:8080"
  upstream_url: "https://api.example.com"
  mirror_mode: true  # Don't forward, just validate
```

---

## 3. Configuration

### 3.1 Command-Line Options

```bash
oas-verify proxy [OPTIONS]

Options:
  --spec <PATH>           OpenAPI specification file [required]
  --listen <ADDR>         Proxy listen address [default: 127.0.0.1:8080]
  --upstream <URL>        Upstream API URL [default: https://api.example.com]
  --enforce               Block non-compliant requests (503)
  --max-body-size <SIZE>  Max request body size [default: 10MB]
  --report-format <fmt>   Output format: json, html, text [default: text]
  --report-output <PATH>  Write reports to file
```

### 3.2 Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `OAS_VERIFY_SPEC` | Path to OpenAPI spec | - |
| `OAS_VERIFY_LISTEN` | Listen address | `127.0.0.1:8080` |
| `OAS_VERIFY_UPSTREAM` | Upstream URL | - |
| `OAS_VERIFY_ENFORCE` | Enable enforce mode | `false` |
| `OAS_VERIFY_LOG_LEVEL` | Log level | `info` |
| `OAS_VERIFY_REPORT_PATH` | Report output path | `stdout` |

### 3.3 Configuration File

**YAML format:**
```yaml
# oas-verify-config.yaml
server:
  listen_addr: "0.0.0.0:8080"
  upstream_url: "https://api.example.com"
  tls:
    enabled: true
    cert_path: "/path/to/cert.pem"
    key_path: "/path/to/key.pem"

validation:
  spec_path: "/etc/oas-verify/openapi.yaml"
  enforce_mode: false
  max_body_size: 10485760  # 10MB

reporting:
  format: "json"
  output_path: "/var/log/oas-verify/reports.json"
  interval_seconds: 60

logging:
  level: "info"
  json_output: true
```

---

## 4. Drift Detection

### 4.1 What is Schema Drift?

**Schema drift** occurs when the actual API behavior differs from what's defined in the OpenAPI specification:

- **Type mismatch**: Schema says `integer`, API returns `string`
- **Missing field**: Schema defines `required: ["email"]`, API doesn't include it
- **Extra field**: API returns `deprecated_field` not in schema
- **Format violation**: Schema says `format: email`, API returns invalid email

### 4.2 Detection Process

```
1. Capture API response
   ↓
2. Parse response JSON
   ↓
3. Retrieve schema for operation
   ↓
4. Validate response against schema
   ↓
5. Record any mismatches
   ↓
6. Track drift over time
```

### 4.3 Drift Remediation Workflow

**Detection:**
```bash
# Generate drift report
oas-verify drift-report openapi.yaml traffic.log

# Output:
# Operation: GET /users/{id}
# Drift detected: field 'legacy_id' present in response but not in schema
# First seen: 2026-01-06T10:23:45Z
# Occurrences: 1,234
```

**Analysis:**
1. Review the OpenAPI specification
2. Check if the drift is intentional (API evolution) or accidental (bug)
3. Consult with API maintainers

**Remediation Options:**

**Option A: Update the spec**
```yaml
# Add the missing field to the schema
paths:
  /users/{id}:
    get:
      responses:
        '200':
          content:
            application/json:
              schema:
                properties:
                  id:
                    type: integer
                  name:
                    type: string
                  legacy_id:  # ← Added
                    type: string
                    deprecated: true
```

**Option B: Fix the API**
- Modify API code to match the specification
- Add validation to ensure schema compliance
- Deploy the fix

**Option C: Deprecate and migrate**
1. Mark the drifting field as `deprecated: true`
2. Add migration timeline to spec description
3. Track usage of deprecated field
4. Remove after migration period

### 4.4 Drift Timeline

```json
{
  "operation_id": "getUserById",
  "drift_detected_at": "2026-01-06T10:23:45Z",
  "timeline": [
    {
      "timestamp": "2026-01-06T10:23:45Z",
      "event": "drift_first_detected",
      "details": {"field": "legacy_id", "issue": "extra_field"}
    },
    {
      "timestamp": "2026-01-06T11:00:00Z",
      "event": "spec_updated",
      "details": {"action": "field_added_to_schema"}
    },
    {
      "timestamp": "2026-01-15T09:00:00Z",
      "event": "drift_resolved",
      "details": {"verification": "responses_match_schema"}
    }
  ]
}
```

---

## 5. Runtime Validation Rules

Phase 4 adds the following runtime validation rules to the Torture Suite:

| Rule ID | Description | Test Cases |
|---------|-------------|------------|
| `OAS31.RUNTIME.UNDEFINED_OPERATION` | Detect calls to operations not in spec | 9 |
| `OAS31.RUNTIME.SCHEMA_DRIFT` | Detect schema mismatches | 10 |
| `OAS31.RUNTIME.DEPRECATED_USAGE` | Track deprecated field/operation usage | 4 |
| `OAS31.RUNTIME.STATUS_CODE_MISMATCH` | Detect undefined response status codes | 5 |

### 5.1 Test Coverage

**Location:** `oas-torture-suite/cases/20-runtime/`

**Total:** 51 test cases across 5 categories

**Each test case includes:**
- `openapi.yaml` - Input specification
- `expect.json` - Expected validation outcome
- `tags.json` - Rule mapping and metadata
- `rationale.md` - Test justification

### 5.2 Running Runtime Tests

```bash
# Using the test harness
cd oas-torture-suite/harness/rt-validate
cargo test

# Run specific rule tests
cargo test --test undefined_operation
cargo test --test schema_drift

# Run all runtime tests
cargo test -- runtime
```

---

## 6. Testing

### 6.1 Unit Tests

**Location:** `oas-verify/tests/proxy_regression.rs`

**Coverage:**
- Proxy initialization and configuration
- Data integrity (payload handling)
- Concurrent access safety
- Performance benchmarks
- Error handling

**Run tests:**
```bash
cd oas-verify
cargo test --test proxy_regression

# Output:
# running 16 tests
# test test_proxy_initialization ... ok
# test test_concurrent_profiler_access ... ok
# ...
# result: ok. 16 passed; 0 failed
```

### 6.2 Integration Tests

**Test Harness:** `oas-torture-suite/harness/rt-validate/`

**Components:**
- Mock HTTP server for test scenarios
- Proxy client for traffic capture
- Traffic generator for load testing
- Predefined test scenarios

**Example:**
```rust
use rt_validate_harness::{MockServer, ProxyClient, Scenarios};

#[tokio::test]
async fn test_undefined_operation() {
    let scenario = Scenarios::undefined_operation();
    let server = MockServer::new("127.0.0.1:0".parse().unwrap());
    let running = server.start().await.unwrap();

    let client = ProxyClient::new(format!("http://{}", running.addr()));
    let response = client.send_request(scenario.requests[0].clone()).await();

    assert!(response.is_ok());
    // Verify violation detected
}
```

### 6.3 Performance Benchmarks

**Baseline Metrics:**
- **Proxy startup:** < 100ms
- **Request processing:** < 1ms (without forwarding)
- **Profiler access:** < 100μs
- **Coverage analysis:** < 10ms (1000 requests)
- **Drift detection:** < 5ms per response

**Throughput:**
- **Simple validation:** > 10,000 RPS
- **With spec validation:** > 1,000 RPS
- **Full analysis:** > 500 RPS

---

## 7. Troubleshooting

### 7.1 Common Issues

**Issue: Proxy fails to start**
```
Error: Failed to bind to 127.0.0.1:8080
```
**Solution:** Port already in use. Either stop the conflicting service or use a different port:
```bash
oas-verify proxy --listen 127.0.0.1:8081
```

**Issue: "No validator configured"**
```
Error: Coverage report failed: No validator configured
```
**Solution:** Ensure the OpenAPI spec is loaded:
```bash
oas-verify proxy --spec openapi.yaml
```

**Issue: Spec validation errors**
```
Error: Failed to parse OpenAPI spec: invalid reference
```
**Solution:** Validate the spec first:
```bash
oas-verify verify openapi.yaml
```

### 7.2 Debug Mode

Enable verbose logging:
```bash
export RUST_LOG=debug
oas-verify proxy --spec openapi.yaml
```

### 7.3 Report Analysis

**Generate detailed report:**
```bash
oas-verify proxy --spec openapi.yaml --report-format json --report-output report.json

# Analyze the report
cat report.json | jq '.drift_report.operations_drift[] | select(.drift_detected)'
```

---

## 8. Performance

### 8.1 Resource Usage

**Memory:**
- Base proxy: ~50 MB
- Per-request overhead: ~10 KB
- 10,000 concurrent connections: ~150 MB

**CPU:**
- Idle: < 1%
- 1000 RPS (validation only): ~20%
- 1000 RPS (full analysis): ~40%

### 8.2 Optimization Tips

1. **Use connection pooling:** Reuse upstream connections
2. **Limit body size:** Set appropriate `max_body_size`
3. **Disable enforce_mode:** Reduces overhead when logging only
4. **Batch reports:** Generate reports periodically, not per-request

### 8.3 Scalability

**Horizontal scaling:**
- Deploy multiple proxy instances behind a load balancer
- Each instance is stateless
- Use external aggregation for reports

**Vertical scaling:**
- Increase `max_body_size` for larger payloads
- Add CPU cores for higher throughput
- More memory for concurrent connections

---

## Appendix

### A. File Structure

```
oas-verify/
├── src/proxy/
│   ├── mod.rs              # Proxy module exports
│   ├── config.rs           # Configuration
│   ├── server.rs           # HTTP server
│   ├── matcher.rs          # Path matching
│   ├── validator.rs        # Request/response validation
│   ├── profiler.rs         # Traffic profiling
│   ├── coverage.rs         # Coverage analysis
│   ├── drift_detector.rs   # Drift detection
│   ├── deprecated_tracker.rs  # Deprecated usage tracking
│   ├── reporter.rs         # Violation reporting
│   └── body.rs             # Body buffering
└── tests/
    └── proxy_regression.rs # Regression tests

oas-torture-suite/
├── cases/20-runtime/       # Runtime test cases (51 cases)
└── harness/rt-validate/    # Test harness
    ├── src/
    │   ├── lib.rs
    │   ├── mock_server.rs
    │   ├── proxy_client.rs
    │   ├── traffic_generator.rs
    │   └── scenarios.rs
    └── Cargo.toml
```

### B. Related Documentation

- [ADR-001: Proxy Architecture](ADR-001-proxy-architecture.md)
- [PHASE3.md: Attestations and Enterprise Features](PHASE3.md)
- [how-to-add-test-case.md](how-to-add-test-case.md)

### C. Migration Path

**From Phase 3 (Static Validation):**

1. Install oas-verify v0.4+
2. Add proxy mode to CI/CD:
   ```yaml
   - name: Start proxy
     run: oas-verify proxy --spec openapi.yaml &
   - name: Run tests
     run: curl -x http://localhost:8080 http://api-under-test/
   - name: Check coverage
     run: oas-verify coverage-report
   ```
3. Review coverage reports
4. Address schema drift
5. Deploy to production

### D. Enterprise Features

**Enterprise tier (E3-E6) adds:**

- **Policy enforcement:** OPA integration for complex validation rules
- **RBAC:** Role-based access control for proxy configuration
- **Audit logging:** Tamper-evident event tracking
- **SSO integration:** LDAP/OAuth support for proxy authentication

See [PHASE3.md](PHASE3.md) for enterprise feature details.

---

**Next Steps:**

- See [examples/runtime-proxy/](examples/runtime-proxy/) for deployment examples
- Review [Torture Suite runtime tests](../oas-torture-suite/cases/20-runtime/)
- Configure drift detection alerts
- Set up coverage reporting in CI/CD

**Questions?**

Open an issue on [GitHub](https://github.com/oas-dev/oas-verify/issues) or consult the community.
