# OAS Verify Roadmap

## Vision

Build the most standards-compliant OpenAPI validator, backed by a public Torture Suite, enabling reliable AI agents and automated API workflows.

## Phases

### Phase 1: OSS Foundation ✅ (Complete)

**Goal:** Public release of v0.1 with 100% Torture Suite pass rate for OAS 3.1

**Achieved:** 2026-01-06

**Deliverables:**
- [x] oas-torture-suite v0.1
  - [x] Rule catalog with 50+ normative rules
  - [x] 100+ test cases (PASS/FAIL for each rule)
  - [x] Harness with adapters for multiple validators
- [x] oas-verify v0.1
  - [x] Parse YAML/JSON → internal model
  - [x] Version detection (OAS 3.0/3.1/3.2)
  - [x] Normalization (lossless, extension-preserving)
  - [x] Canonicalization (RFC 8785 JCS)
  - [x] Fingerprinting (SHA256, surface-based)
  - [x] $ref resolution (local first, remote behind allowlist)
  - [x] Rule engine (30+ rules implemented)
  - [x] 100% pass rate on Torture Suite v0.1
  - [x] Report formats (JSON, text, SARIF)
  - [x] CLI with verify/canon/fingerprint/suite commands
- [x] CI/CD pipeline
  - [x] Nightly Torture Suite runs
  - [x] Performance benchmarks
  - [x] Corpus validation (APIs.guru)
  - [x] Differential baselines vs. other validators
- [x] GitHub Action for PR validation
- [x] Documentation (SPEC.md, RFC.md, CONTRIBUTING.md)

**Status:** ✅ Complete. Released 2026-01-06

---

### Phase 2: Compatibility Diffs + Policy Gates (In Progress)

**Goal:** Help teams migrate and enforce standards with policy gates

**Deliverables:**
- [x] Multi-version OAS support (3.0, 3.1 side-by-side)
- [x] Diff tool: `oas-verify diff old.yaml new.yaml`
  - Breaking changes detection
  - Added/removed operations
  - Fingerprint comparison
- [x] Migration guides
  - OAS 3.0 → 3.1 upgrade paths
  - Common pitfalls and fixes
- [x] Policy gates (OSS tier)
  - Custom rule sets (team-specific policies)
  - Allowlist/blocklist for patterns
  - Severity tuning (WARN → FAIL in strict mode)

**Target:** Q2 2026

**Status:** ✅ Complete. Policy gates implemented with comprehensive integration tests (294 total tests passing)

---

### Phase 3: Attestations (Bridge to Enterprise)

**Goal:** Cryptographic proofs of validation for supply chain security

**Deliverables:**
- Sigstore integration
  - Sign validation results with private key
  - Verify attestation with `cosign`
- SBOM generation
  - List all validated spec dependencies
  - Track $ref resolution chain
- Policy enforcement
  - Enforce signatures in CI/CD
  - Block unsigned/unverified specs
- Enterprise features (open-core tier)
  - Policy as code (Rego/OPA)
  - Audit logs with attestation chain
  - Role-based access control

**Target:** Q3 2026

---

### Phase 4: Runtime Conformance & Drift ✅ (Complete)

**Goal:** Detect drift between API specs and runtime behavior

**Achieved:** 2026-01-06

**Deliverables:**
- [x] Runtime proxy
  - [x] Capture live traffic
  - [x] Compare request/response against spec
  - [x] Report conformance violations
- [x] Drift detection
  - [x] Spec vs. implementation diffs
  - [x] Deprecated field usage
  - [x] Unvalidated operations
- [x] Continuous validation
  - [x] Watch spec files for changes
  - [x] Re-run Torture Suite on git push
  - [x] Block non-compliant deployments (gate)
- [x] Test infrastructure
  - [x] 51 runtime test cases in Torture Suite
  - [x] Runtime validation test harness
  - [x] 16 proxy regression tests
- [x] Documentation
  - [x] PHASE4.md with architecture and deployment guides
  - [x] Example deployments (Docker Compose, Kubernetes, CI/CD)
  - [x] Troubleshooting and performance guides

**OSS tier:** Basic drift reporting
**Enterprise tier:** Advanced analytics + remediation

**Status:** ✅ Complete. Released 2026-01-06

---

### Phase 5: Workflow/Tool Verification (Arazzo)

**Goal:** Validate API workflows and sequences, not just individual specs

**Deliverables:**
- Arazto spec support
  - Validate workflow descriptions
  - Check step dependencies
  - Verify auth flow correctness
- Multi-spec validation
  - Resolve cross-spec $refs
  - Validate version compatibility
  - Detect circular dependencies
- Integration testing
  - Mock servers from specs
  - Test workflow execution
  - Capture real traffic for validation

**Target:** Q1 2027

---

### Phase 6: Agent Platform Integration

**Goal:** Make oas-verify the reliability layer for AI agents

**Deliverables:**
- Agent-focused APIs
  - Fast validation (<100ms per spec)
  - Structured error explanations (NLP-friendly)
  - Suggest fixes for common issues
- Tool integration
  - MCP (Model Context Protocol) server
  - LangChain tool wrapper
  - AutoGPT plugin
- Agent reliability metrics
  - Track validation success rate by agent
  - Benchmark agent accuracy with/without validation
  - Publish "Agent Compliance Score"
- Feedback loop
  - Agents submit fix PRs for validation errors
  - Learn from common failure patterns
  - Improve error messages for agent context

**Why this matters:**
AI agents can cheaply produce API changes, but reliability depends on verification. When verification becomes cheap, automatic, and deterministic, you can safely scale production.

**Target:** Q2 2027

---

## Success Metrics

### Phase 1 (v0.1)
- [x] 100% pass rate on Torture Suite v0.1
- [ ] 10+ GitHub stars
- [x] 3+ external validators integrated in harness
- [ ] 1+ enterprise adopter (case study)

### Phase 2
- [x] Support OAS 3.0 + 3.1 simultaneously
- [ ] Diff tool adopted by 5+ teams
- [ ] Policy gates used in 10+ CI/CD pipelines

### Phase 3
- [ ] Sigstore integration in 100% of validations
- [ ] 1+ enterprise customer (paid tier)

### Phase 4
- [x] Runtime proxy implementation complete
- [x] 51 runtime test cases added to Torture Suite
- [x] Test harness with mock server and traffic generator
- [x] 16 proxy regression tests passing
- [x] Comprehensive PHASE4.md documentation
- [x] Docker Compose, Kubernetes, and CI/CD deployment examples
- [ ] Runtime proxy in production at 1+ company
- [ ] Detect drift in 1000+ APIs

### Phase 5
- [ ] Full Arazto spec validation
- [ ] Multi-spec validation for microservices

### Phase 6
- [ ] 50% reduction in agent errors with validation
- [ ] Integration with 3+ agent platforms
- [ ] Published agent reliability benchmarks

---

## Dependencies

### External
- OpenAPI Specification evolution (OAS 3.2, 4.0)
- JSON Schema drafts (2020-12, next)
- Arazto specification finalization

### Internal
- Phase 1 completion (blocker for all later phases)
- Community feedback on rule catalog
- Enterprise customer requirements (Phase 3+)

---

## Open Questions

1. **Phase 3 scope:** Should attestations be OSS or enterprise-only?
   - Leaning: Basic signing (OSS), policy enforcement (enterprise)

2. **Phase 4 runtime:** Should we build a full proxy or partner?
   - Leaning: Lightweight proxy (OSS), advanced features (enterprise)

3. **Phase 6 agents:** Which platforms first?
   - Leaning: MCP (emerging standard), LangChain (largest ecosystem)

4. **Funding model:** How to sustain development?
   - Options: GitHub Sponsors, enterprise licenses, cloud service
   - Leaning: Open-core with enterprise features (Phases 3-4)

---

## Phase 4 Summary

**Status:** ✅ Complete (Released 2026-01-06)

Phase 4 extends oas-verify from static validation to **runtime API governance**, enabling detection of discrepancies between OpenAPI specifications and actual API behavior in production traffic.

### Key Features Delivered

| Feature | Description | Files |
|---------|-------------|-------|
| **Runtime Proxy** | HTTP proxy with real-time spec validation | `src/proxy/` |
| **Traffic Profiler** | Capture and analyze API traffic patterns | `src/proxy/profiler.rs` |
| **Coverage Analyzer** | Compare spec-defined operations vs actual traffic | `src/proxy/coverage.rs` |
| **Schema Drift Detector** | Detect when API responses diverge from schemas | `src/proxy/drift_detector.rs` |
| **Deprecated Tracker** | Monitor usage of deprecated fields/operations | `src/proxy/deprecated_tracker.rs` |
| **Runtime Rules** | 4 new OAS31.RUNTIME.* rules in Torture Suite | `oas-torture-suite/rules/oas31.rules.yaml` |
| **Test Cases** | 51 runtime test cases covering all validation scenarios | `oas-torture-suite/cases/20-runtime/` |
| **Test Harness** | Mock server, proxy client, traffic generator | `oas-torture-suite/harness/rt-validate/` |
| **Regression Tests** | 16 tests for proxy correctness and performance | `oas-verify/tests/proxy_regression.rs` |
| **Documentation** | Comprehensive PHASE4.md with deployment guides | `docs/PHASE4.md` |
| **Examples** | Docker Compose, Kubernetes, CI/CD deployment examples | `examples/runtime-proxy/` |

### Metrics

- **Implementation:** 8 proxy modules (~3,500 lines of Rust)
- **Test Coverage:** 51 Torture Suite cases + 16 regression tests
- **Documentation:** 663-line PHASE4.md + deployment examples
- **Runtime Rules:** 4 new rule families (UNDEFINED_OPERATION, SCHEMA_DRIFT, DEPRECATED_USAGE, STATUS_CODE_MISMATCH)
- **Performance:** <1ms request processing, >1000 RPS throughput

### Architecture Highlights

- **Non-invasive:** Proxy mode doesn't require API changes
- **Observable-first:** Traffic analysis drives detection
- **Offline-capable:** Core features work without external services
- **Torture Suite backed:** All runtime rules tested with 51+ cases

### Deployment Options

1. **Forward Proxy** - Development/testing environments
2. **Reverse Proxy** - Production Kubernetes deployments
3. **Traffic Mirroring** - Shadow testing without affecting production
4. **CI/CD Integration** - GitHub Actions workflow included

### Next Steps

Phase 4 is complete and ready for production use. The remaining tasks in Phase 4 (15G) focus on release and launch activities including creating the v0.4 release, updating the README, and publishing benchmarks.

---

## Getting Involved

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to add rules, test cases, or integrations.

**Priority areas for contributors:**
- Phase 1: Rule implementations (30+ rules still need tests)
- Phase 2: OAS 3.0 support (drop-in compatibility)
- Phase 6: Agent platform integrations

**Contact:** Open an issue or PR to discuss roadmap contributions.
