# Changelog

All notable changes to oas-verify are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.5.0-pre.1] - 2026-01-07

### Added - Phase 5 (Pre-release): Workflow/Tool Verification

- Arazzo parsing and workflow validation CLI (`parse-arazzo`)
- Cross-spec dependency graphing with workflow support (`deps --include-workflows`)
- Multi-spec Torture Suite runner (`suite-multi`)
- Experimental workflow executor (`exec-workflow`)

## [0.4.0] - 2026-01-06

### Added - Phase 4: Runtime Conformance & Drift Detection

#### Runtime Validation Proxy
- Forward/reverse proxy modes for development and production
- Real-time request/response validation against OpenAPI specs
- Enforce mode to block non-compliant requests (HTTP 503)
- YAML configuration file support (TLS, logging, upstream config)
- Configurable buffer size for request/response bodies

#### Traffic Profiling & Coverage Analysis
- Operation coverage analysis (spec-defined vs actual traffic)
- Undefined operation detection
- Traffic pattern tracking (request rates, parameter usage)
- Machine-readable JSON export for reports

#### Schema Drift Detection
- Type mismatch detection (response vs schema)
- Missing field detection
- Extra field detection
- Timeline tracking for when drift was detected

#### Deprecated Field Usage Tracking
- Call frequency statistics
- Usage timeline trends
- Per-operation and per-field breakdowns

#### Continuous Validation
- File watcher daemon (`oas-verify watch`) for continuous validation
- Git hooks integration (`oas-verify install-hook/uninstall-hook`)
- Pre-commit and pre-push hook support
- CI/CD deployment gate with drift thresholding

#### Torture Suite Runtime Rules
- 4 new OAS31.RUNTIME.* rule families
- 51 runtime test cases in `oas-torture-suite/cases/20-runtime/`
- Runtime validation test harness with mock server and traffic generator
- 16 proxy regression tests

#### Documentation & Examples
- Comprehensive PHASE4.md documentation (663 lines)
- Deployment examples: Docker Compose, Kubernetes, CI/CD
- GitHub Actions workflow for runtime validation
- Architecture decision record (ADR-001)

### Changed
- Improved performance: <1ms request processing overhead
- Support for traffic >1000 RPS throughput

### Fixed
- Concurrent access safety for profiler modules
- Binary data and Unicode content preservation

## [0.3.0] - 2026-01-06

### Added - Phase 3: Attestations

#### Sigstore Integration
- Sign validation results with private key
- Verify attestations with cosign CLI
- Attestation chain tracking

#### SBOM Generation
- SPDX format generation (ISO/IEC 21456)
- CycloneDX format generation
- Dependency tracking for all validated specs
- $ref resolution chain recording

#### Policy Enforcement
- `--require-signature`: Block unsigned specs
- `--allowed-signers`: Enforce trust policies
- CI/CD signature gate enforcement

#### Enterprise Features (Open-Core)
- OPA/Rego policy engine integration
- Audit logs with hash-chain integrity
- Role-Based Access Control (RBAC)

### Changed
- 294 total tests passing
- Enterprise feature end-to-end tests

## [0.2.0] - 2026-01-06

### Added - Phase 2: Compatibility Diffs + Policy Gates

#### Multi-version OAS Support
- OAS 3.0 and 3.1 side-by-side support
- Version detection and routing

#### Diff Tool
- `oas-verify diff old.yaml new.yaml`
- Breaking changes detection
- Fingerprint comparison
- Added/removed operations tracking

#### Policy Gates (OSS tier)
- Custom rule sets
- Allowlist/blocklist for patterns
- Severity tuning (WARN → FAIL in strict mode)

## [0.1.0] - 2026-01-06

### Added - Phase 1: OSS Foundation

#### Core Validation
- Parse YAML/JSON → internal model
- Version detection (OAS 3.0/3.1/3.2)
- Lossless normalization with extension preservation
- Canonicalization (RFC 8785 JCS)
- Fingerprinting (SHA256, surface-based)
- $ref resolution (local first, remote behind allowlist)
- Rule engine (30+ rules implemented)

#### CLI Commands
- `oas-verify verify`: Validate OpenAPI specs
- `oas-verify canon`: Output canonical JSON
- `oas-verify fingerprint`: Generate spec fingerprint
- `oas-verify suite`: Run Torture Suite

#### Report Formats
- JSON output
- Text output
- SARIF format

#### Torture Suite v0.1
- Rule catalog with 50+ normative rules
- 100+ test cases (PASS/FAIL for each rule)
- Harness with adapters for multiple validators

#### CI/CD
- Nightly Torture Suite runs
- Performance benchmarks
- Corpus validation (APIs.guru)
- GitHub Action for PR validation

---

[0.5.0-pre.1]: https://github.com/your-org/oas-verify/releases/tag/v0.5.0-pre.1
[0.4.0]: https://github.com/your-org/oas-verify/releases/tag/v0.4.0
[0.3.0]: https://github.com/your-org/oas-verify/releases/tag/v0.3.0
[0.2.0]: https://github.com/your-org/oas-verify/releases/tag/v0.2.0
[0.1.0]: https://github.com/your-org/oas-verify/releases/tag/v0.1.0
