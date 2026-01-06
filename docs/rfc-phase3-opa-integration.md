# RFC: Phase 3 Enterprise - OPA/Rego Integration Strategy

**Version:** 0.1
**Date:** 2026-01-06
**Status:** Proposed
**Related Tasks:** 759, 760-769

## Abstract

This RFC specifies the Open Policy Agent (OPA) integration strategy for oas-verify Phase 3 enterprise features, enabling "policy as code" for API validation governance. The design selects **embedded OPA via WASM** over external server architecture, maintaining offline-first operations while enabling sophisticated policy evaluation.

## 1. Motivation

### 1.1 Why Policy as Code Matters

OpenAPI validation in enterprise environments requires more than standards compliance:
- **Breaking change policies**: "No breaking changes without VP approval"
- **Team ownership rules**: "Payment API changes must be validated by platform team"
- **Compliance gates**: "PII endpoints must have security schemes defined"
- **Release orchestration**: "Production deployments require signed attestations"

Static rule sets (current policy gates) are insufficient for these use cases. Organizations need:
1. Expressive policy language (boolean logic, data queries, constraints)
2. Version-controlled policies in git alongside code
3. Reusable policy libraries across teams
4. Audit trails of policy decisions

### 1.2 Current State

**Phase 2 (OSS)** provides:
- Rule filtering (allow/block patterns)
- Severity tuning (WARN → ERROR)
- Minimum severity thresholds
- Simple YAML/JSON policy files

**Limitations:**
- No conditional logic ("if production then require X")
- No data externalization (team lists, approved signer databases)
- No policy composition (reusable building blocks)
- No decision provenance (why was this allowed/blocked?)

### 1.3 Project Alignment

- **Offline-first**: Embedded WASM runs locally, no network required
- **Deterministic**: Same inputs = same policy decision
- **OSS-friendly**: OPA is CNCF project, permissively licensed
- **Enterprise-ready**: Foundation for RBAC, audit logs, multi-tenancy

## 2. Design Decision: Embedded OPA via WASM

### 2.1 Decision

**Use embedded OPA evaluation via WebAssembly (WASM)**

**Architecture:**
```
┌─────────────────────────────────────────────────────────────┐
│                    oas-verify binary                         │
│                                                               │
│  ┌───────────────┐     ┌─────────────────────────────────┐  │
│  │ Validation    │────>│   Policy Context JSON            │  │
│  │   Pipeline    │     │   { spec, report, user, env }    │  │
│  └───────────────┘     └─────────────┬───────────────────┘  │
│                                      │                       │
│                                      v                       │
│  ┌─────────────────────────────────────────────────────┐   │
│  │         OPA WASM Runtime (rego-wasm)                │   │
│  │  ┌──────────────────────────────────────────────┐  │   │
│  │  │  Load .rego policies from --opa-policy dir   │  │   │
│  │  │  Build input JSON from validation context    │  │   │
│  │  │  Evaluate: allow = data.oas_verify.allow     │  │   │
│  │  └──────────────────────────────────────────────┘  │   │
│  └─────────────────────────────────────────────────────┘   │
│                                      │                       │
│                                      v                       │
│  ┌─────────────────────────────────────────────────────┐   │
│  │         Decision: { allow, deny, reason }           │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

### 2.2 Rationale for Embedded WASM

| Factor | Embedded WASM | External OPA Server |
|--------|---------------|---------------------|
| **Offline support** | ✅ Works offline | ❌ Requires network |
| **Startup time** | ~50ms WASM load | ~100ms connection |
| **Policy distribution** | Git + files | Server config management |
| **Determinism** | ✅ Reproducible | ❌ Server state varies |
| **Binary size** | +2-5MB | No change |
| **Performance** | <10ms per eval | ~20ms per eval + network |
| **Scalability** | Single host | Multi-tenant server |
| **Dev experience** | Edit files, rerun | Push policies to server |
| **OSS tier** | ✅ Fully functional | ❌ Requires infra |

**Decision: Embedded WASM** - Aligns with project's offline-first, deterministic, OSS-friendly principles. External OPA server could be offered as future enterprise option for centralized policy management.

### 2.3 Technology Stack

**Primary dependency:** `opa-wasm` crate
- Rust bindings for OPA WASM bundles
- Maintained by OPA contributors
- Loads pre-compiled `.rego.wasm` files

**Build-time tool:** `opa` CLI
- Compiles `.rego` → `.rego.wasm`
- Optional: ship with pre-compiled policies

**Alternative** (if `opa-wasm` unmaintained): `wasmtime` + custom OPA bundle loading
- Lower-level WASM runtime
- More manual integration work

## 3. Policy Evaluation Design

### 3.1 Policy Context Input

The JSON input passed to OPA policies contains:

```json
{
  "spec": {
    "fingerprint": "sha256:abc123...",
    "oas_version": "3.1",
    "title": "My API",
    "paths": ["/users", "/posts"],
    "has_security": true,
    "breaking_changes": 0
  },
  "validation": {
    "outcome": "PASS",
    "error_count": 0,
    "warn_count": 2,
    "info_count": 5
  },
  "attestation": {
    "signed": true,
    "signer_email": "alice@example.com",
    "timestamp": 1736123456
  },
  "environment": {
    "git_branch": "main",
    "ci": true,
    "tier": "production"
  },
  "user": {
    "identity": "alice@example.com",
    "roles": ["admin", "platform-team"]
  },
  "diff": {
    "has_breaking_changes": false,
    "operations_added": 2,
    "operations_removed": 0
  }
}
```

### 3.2 Policy Entry Point

**Default entry rule:** `data.oas_verify.allow`

**Example policy (`allow-production.rego`):**
```rego
package oas_verify

default allow = false

allow {
    # Production requires valid attestation
    input.attestation.signed
    input.attestation.signer_email in data.approved_signers[production]

    # No breaking changes allowed
    not input.diff.has_breaking_changes

    # Must pass validation
    input.validation.outcome == "PASS"

    # Require security for PII paths
    not pii_endpoints_without_security()
}

# Helper: Check for PII endpoints lacking security
pii_endpoints_without_security() {
    some path
    input.spec.pii_paths[path]
    not input.spec.security_schemes[path]
}
```

### 3.3 Policy Decision Output

```json
{
  "allow": true,
  "reason": "Policy satisfied: signed by approved signer, no breaking changes",
  "policy_id": "allow-production",
  "violations": []
}
```

Or for deny:

```json
{
  "allow": false,
  "reason": "Breaking changes detected in production",
  "policy_id": "allow-production",
  "violations": [
    {
      "rule": "no_breaking_changes",
      "message": "Payment endpoint removed from v2 API"
    }
  ]
}
```

## 4. CLI Interface

### 4.1 New Flags

```bash
# Load OPA policies from directory
oas-verify verify openapi.yaml --opa-policy ./policies

# Optional: specify entry rule (default: data.oas_verify.allow)
oas-verify verify openapi.yaml --opa-policy ./policies --opa-entry "data.oas_verify.custom_gate"

# Pass external data for policy evaluation (JSON/YAML)
oas-verify verify openapi.yaml --opa-policy ./policies --opa-data ./policy-data.json

# Dry-run: evaluate policy but don't fail
oas-verify verify openapi.yaml --opa-policy ./policies --opa-dry-run
```

### 4.2 Policy Directory Structure

```
policies/
├── oas_verify/
│   ├── allow-production.rego      # Main gate rule
│   ├── helpers.rego               # Reusable helpers
│   └── data.json                  # Approved signers, teams, etc.
├── compiled/
│   └── oas_verify.rego.wasm       # Pre-compiled bundle (optional)
└── tests/
    ├── test_production_policy.rego
    └── test_breaking_changes.rego
```

### 4.3 Integration with Existing Features

**Policy gates + OPA (combined):**
```bash
# First apply static policy gates, then OPA evaluation
oas-verify verify openapi.yaml \
  --policy base-policy.yaml \
  --opa-policy ./policies
```

**Attestation + OPA (policy-based signature requirements):**
```bash
# OPA policy decides if signature is required
oas-verify verify openapi.yaml \
  --opa-policy ./policies \
  --attestation openapi.yaml.sigstore
```

## 5. Policy Examples

### 5.1 Breaking Change Approval

```rego
package oas_verify

allow {
    not input.diff.has_breaking_changes
}

allow {
    input.diff.has_breaking_changes
    input.approvals["breaking_changes"]
    input.approvals["breaking_changes"].approved_by in data.approvers[vp_engineering]
}
```

### 5.2 Team-Based Validation

```rego
package oas_verify

allow {
    # Platform team owns all changes to core APIs
    input.spec.api_tier == "core"
    "platform-team" in input.user.roles
}

allow {
    # Service teams own their own APIs
    input.spec.api_tier == "service"
    input.spec.team == input.user.team
}
```

### 5.3 PII Compliance Gate

```rego
package oas_verify

import future.keywords.if

allow if not pii_violations()

pii_violations[violations] {
    some path
    is_pii_endpoint[path]
    not has_security_scheme[path]

    violations := {
        "rule": "pii_security_required",
        "message": sprintf("PII endpoint %s requires security scheme", [path])
    }
}

is_pii_endpoint[path] {
    endswith(path, "/users")
}

is_pii_endpoint[path] {
    endswith(path, "/payments")
}

has_security_scheme[path] {
    input.spec.security_schemes[path]
}
```

### 5.4 Multi-Environment Policy

```rego
package oas_verify

default allow = false

allow {
    input.environment.tier == "development"
    input.validation.outcome == "PASS"
}

allow {
    input.environment.tier == "staging"
    input.validation.outcome == "PASS"
    input.attestation.signed
}

allow {
    input.environment.tier == "production"
    input.validation.outcome == "PASS"
    input.attestation.signed
    input.attestation.signer_email in data.approved_signers[production]
    not input.diff.has_breaking_changes
}
```

## 6. Implementation Tasks

### 6.1 Phase 3D-1: Core OPA Integration (E5)

- [ ] Add `opa-wasm` dependency to Cargo.toml
- [ ] Implement `policy/opa.rs` module
  - [ ] Load .rego.wasm bundles from directory
  - [ ] Build input JSON from validation context
  - [ ] Evaluate entry rule and parse output
  - [ ] Handle errors (policy load, eval failure)
- [ ] Implement `--opa-policy <dir>` CLI flag
- [ ] Implement `--opa-entry <rule>` CLI flag (optional)
- [ ] Add integration tests for policy evaluation

### 6.2 Phase 3D-2: Policy Context Builder (E5)

- [ ] Define `PolicyContext` struct with all fields
- [ ] Implement `PolicyContext::from_validation()` builder
- [ ] Extract spec metadata (fingerprint, paths, security)
- [ ] Extract validation summary (outcome, counts)
- [ ] Extract attestation data (if present)
- [ ] Extract environment (git branch, CI detection)
- [ ] Serialize to JSON for OPA input

### 6.3 Phase 3D-3: External Data Support (E5)

- [ ] Implement `--opa-data <file>` flag
- [ ] Load JSON/YAML data files
- [ ] Merge into OPA input as `input.external_data`
- [ ] Support multiple data files (merged with priority)

### 6.4 Phase 3D-4: Policy Testing (E5)

- [ ] Add `--opa-test <dir>` flag for policy testing
- [ ] Load test cases from `policies/tests/`
- [ ] Run OPA's built-in test framework
- [ ] Report test failures

### 6.5 Phase 3D-5: Documentation (E6)

- [ ] Write policy development guide
- [ ] Document policy context schema
- [ ] Provide example policies (breaking changes, PII, RBAC)
- [ ] Create policy testing guide

## 7. Integration with Audit Logs

**Policy decision becomes part of audit trail:**

```json
{
  "timestamp": 1736123456,
  "actor": {
    "identity": "alice@example.com",
    "roles": ["admin"]
  },
  "action": "validate",
  "spec_hash": "sha256:abc123...",
  "attestation": {
    "signed": true,
    "signer_email": "alice@example.com"
  },
  "policy_evaluation": {
    "engine": "opa",
    "policy_id": "allow-production",
    "entry_rule": "data.oas_verify.allow",
    "decision": "allow",
    "reason": "Policy satisfied",
    "eval_duration_ms": 8
  },
  "validation_report": { ... }
}
```

## 8. Alternatives Considered

### 8.1 External OPA Server (Rejected)

**Pros:**
- Centralized policy management
- Policy updates without binary changes
- Multi-tenant support
- Policy versioning/rollback

**Cons:**
- Requires network (violates offline-first)
- Additional infrastructure (SPOF)
- Latency (~20ms vs ~5ms)
- Not OSS-friendly (requires deployment)

**Decision:** Rejected for OSS tier. May offer as enterprise option for orgs with existing OPA infrastructure.

### 8.2 Custom Policy Language (Rejected)

**Pros:**
- No external dependencies
- Full control over feature set
- Smaller binary size

**Cons:**
- Reinventing the wheel
- Learning curve for users
- No ecosystem/tooling
- Maintenance burden

**Decision:** Rejected. OPA is industry standard with strong ecosystem.

### 8.3 CEL (Common Expression Language) (Rejected)

**Pros:**
- Simpler than Rego
- Good for simple boolean expressions
- Used in Kubernetes ( admission controllers)

**Cons:**
- Limited expressiveness (no complex queries, no recursion)
- No built-in testing framework
- Less suitable for complex policy logic

**Decision:** Rejected. Rego's expressiveness is needed for enterprise policies.

## 9. Migration Path

### 9.1 From Static Policy Gates

**Current (YAML):**
```yaml
allow_rules:
  - "OAS31.STRUCT.**"
min_severity: error
```

**Migrated to OPA:**
```rego
package oas_verify

allow {
    # Equivalent: allow structural rules only
    count({rule | input.validation.rules_allowed[block]}) > 0

    # Equivalent: min_severity: error
    input.validation.error_count == 0
}
```

### 9.2 Hybrid Approach

Support both static gates and OPA policies:
```bash
# Apply static gates first, then OPA
oas-verify verify openapi.yaml \
  --policy base-gates.yaml \
  --opa-policy ./enterprise-policies
```

## 10. Security Considerations

### 10.1 Policy Injection

**Threat:** Malicious policy file could bypass validation

**Mitigations:**
- Policies loaded from user-controlled paths only
- No implicit policy loading from system directories
- Policy path validated (must be within workspace or explicit path)

### 10.2 Data Leakage

**Threat:** Policy input contains sensitive data (API keys, PII)

**Mitigations:**
- Policy input excludes request/response examples
- Redacted fields documented in schema
- Audit logs exclude sensitive input data

### 10.3 Denial of Service

**Threat:** Expensive Rego policies (infinite loops, deep recursion)

**Mitigations:**
- OPA WASM sandbox (resource limits)
- Policy evaluation timeout (default: 5s)
- Query limits (max results, max recursion depth)

## 11. Performance Targets

| Metric | Target | Notes |
|--------|--------|-------|
| Policy load time | <100ms | One-time cost at startup |
| Evaluation time | <10ms | Per validation (typical policy) |
| Memory overhead | <50MB | WASM runtime + policy bundle |
| Binary size increase | <5MB | OPA WASM runtime |

## 12. Open Questions

1. **Policy distribution**: Ship pre-compiled policies or compile at runtime?
   - **Recommendation**: Compile at runtime (supports user policy editing)

2. **Policy versioning**: How to handle policy schema evolution?
   - **Recommendation**: Semantic versioning in policy package name (e.g., `oas_verify.v2.allow`)

3. **Policy errors**: Fail validation or continue without policy?
   - **Recommendation**: Fail validation by default, `--opa-continue-on-error` flag for dev

## 13. Acceptance Criteria

Task 759 is complete when:
1. ✅ Embedded WASM vs external server decision documented
2. ✅ Rationale for decision explained
3. ✅ Policy evaluation architecture designed
4. ✅ CLI interface specified
5. ✅ Example policies provided
6. ✅ Integration with attestation/audit logs planned
7. ✅ Implementation tasks identified

## 14. References

- [OPA Documentation](https://www.openpolicyagent.org/)
- [Rego Language Reference](https://www.openpolicyagent.org/docs/latest/policy-language/)
- [OPA-WASM Rust Crate](https://crates.io/crates/opa-wasm)
- [CNCF Policy as Code Working Group](https://tag-security.cncf.io/wg-policy-as-code/)
- [Kubernetes Admission Control with OPA](https://kubernetes.io/docs/concepts/security/controlling-access/)
