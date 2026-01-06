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

### Phase 4: Runtime Conformance & Drift (Open-Core)

**Goal:** Detect drift between API specs and runtime behavior

**Deliverables:**
- Runtime proxy
  - Capture live traffic
  - Compare request/response against spec
  - Report conformance violations
- Drift detection
  - Spec vs. implementation diffs
  - Deprecated field usage
  - Unvalidated operations
- Continuous validation
  - Watch spec files for changes
  - Re-run Torture Suite on git push
  - Block non-compliant deployments (gate)

**OSS tier:** Basic drift reporting
**Enterprise tier:** Advanced analytics + remediation

**Target:** Q4 2026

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

## Getting Involved

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to add rules, test cases, or integrations.

**Priority areas for contributors:**
- Phase 1: Rule implementations (30+ rules still need tests)
- Phase 2: OAS 3.0 support (drop-in compatibility)
- Phase 6: Agent platform integrations

**Contact:** Open an issue or PR to discuss roadmap contributions.
