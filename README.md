# OAS Verify and OAS Torture Suite

[![Torture Suite](https://img.shields.io/badge/Torture%20Suite-nightly-blue)](reports/nightly/summary.json)
[![Performance](https://img.shields.io/badge/Performance-nightly-green)](reports/nightly/perf.json)
[![Corpus](https://img.shields.io/badge/Corpus-nightly-orange)](reports/nightly/corpus.json)
[![Sigstore](https://img.shields.io/badge/Sigstore-Integrated-blueviolet)](docs/rfc-phase3-attestations.md)
[![SBOM](https://img.shields.io/badge/SBOM-Generated-cyan)](.github/workflows/sbom.yml)
[![Policy](https://img.shields.io/badge/Policy-Enforced-red)](docs/signature-policy-guide.md)

A standards-compliant OpenAPI validator backed by a public, versioned Torture Suite.

## Overview

This project provides two open-source artifacts:

1. **oas-torture-suite** — A public conformance test battery for OpenAPI documents
2. **oas-verify** — A Rust validator designed to pass 100% of the Torture Suite

### Why This Matters

AI (and humans) can cheaply produce changes, but reliability depends on verification. When verification becomes cheap, automatic, and deterministic, you can safely scale production.

For AI agents, **tool reliability is a first-order constraint for agent reliability**. OpenAPI is the lingua franca for API tool contracts.

## Status

> **v0.4.0** | Target: OAS 3.0 + 3.1 + 3.2 | [SPEC.md](SPEC.md) | [RFC.md](RFC.md) | [TODO.md](TODO.md) | [OAS_VERSION_TARGET.md](OAS_VERSION_TARGET.md) | **Pre-release:** v0.5.0-pre.1

### Latest Release: v0.4.0 — Phase 4: Runtime Conformance & Drift Detection

**[Release Notes](releases/v0.4.0.md)** | **[v0.3.0 Release Notes](releases/v0.3.0.md)**

#### New in v0.4.0

- **Runtime proxy**: Forward/reverse modes with request/response validation
- **Drift detection**: Schema mismatches, missing/extra fields, deprecated usage
- **Continuous validation**: Watch mode, git hooks, CI gates
- **Coverage + profiling**: Operation coverage and traffic profiling exports

### Pre-release: v0.5.0-pre.1 — Phase 5: Workflow/Tool Verification (Arazzo)

**[Pre-release Notes](releases/v0.5.0-pre.1.md)**

#### New in v0.5.0-pre.1

- **Arazzo parsing + validation**: Parse/validate workflow descriptions
- **Multi-spec workflows**: Cross-spec $ref resolution + dependency graphs
- **Workflow execution (experimental)**: Execute workflows against live APIs
- **Suite + tooling**: `suite-multi`, `deps`, and mock server scaffolding

#### Quick Start

```bash
# Install
cargo install oas-verify --version 0.4.0

# Sign your spec
oas-verify sign openapi.yaml

# Verify in CI/CD
oas-verify verify openapi.yaml --require-signature --allowed-signers trusted-keys.json
```

#### What's New by Phase

| Phase | Release | Features |
|-------|---------|----------|
| 1 | v0.1 | OSS foundation: Torture Suite v0.1 + 100% pass rate |
| 2 | v0.2 | Compatibility diffs, policy gates, multi-version OAS support |
| 3 | v0.3 | Attestations, SBOMs, enterprise features |
| 4 | v0.4 | Runtime conformance & drift detection (current release) |
| 5 | v0.5 (pre) | Workflow/tool verification (Arazzo) |

## Hero Claim

**Most standards-compliant OpenAPI validator**, backed by a public Torture Suite (objective, reproducible, versioned).

### Hero Claim #2: Standards-Compliance Backed by Torture Suite

We provide objective proof of standards compliance through a public, versioned Torture Suite. Anyone can reproduce our results.

#### How to Verify Our Claim

```bash
# Clone the suite
git clone https://github.com/your-org/oas-torture-suite
cd oas-torture-suite

# Run the harness against oas-verify
cargo run --bin harness -- run --adapter oas-verify

# Check the results
cat reports/summary.json  # Pass rate, test counts
cat reports/failures.json  # Detailed failures with diffs
```

#### What the Suite Tests

Each test case includes:
- **openapi.yaml** — Minimal spec that tests one rule
- **expect.json** — Expected validation outcome (PASS/FAIL/ERROR)
- **rationale.md** — Link to spec section (MUST/SHALL requirement)
- **tags.json** — Category, rule ID, metadata

#### Example: Missing `info` Field

**Test case:** `cases/01-structure/missing-root-info/`

**openapi.yaml:**
```yaml
openapi: 3.1.0
paths: {}
```

**expect.json:**
```json
{
  "outcome": "FAIL",
  "errors": [
    {
      "code": "OAS31.STRUCT.MISSING_INFO",
      "message": "Required root field 'info' is missing",
      "location": "#"
    }
  ]
}
```

**rationale.md:**
> OAS 3.1 §4.8.1: "The root object MUST contain 'info' field"

**Result:** Validator detects missing `info` → PASS

#### Public Receipts

- **Suite version:** `oas-torture-suite/suite.yaml`
- **Harness source:** `oas-torture-suite/harness/`
- **Nightly results:** `reports/nightly/summary.json`
- **Rule catalog:** `oas-torture-suite/rules/oas31.rules.yaml`

Anyone can fork, modify tests, and compare. No black-box "trust us."

#### Secondary Leaderboards

- **Fastest validator:** Benchmark via `reports/nightly/perf.json`
- **Most real-world specs:** Corpus validation via `reports/nightly/corpus.json`

## Key Design Principles

| Principle | Description |
|-----------|-------------|
| **Normative-first** | OpenAPI spec text (MUST/SHALL) is authoritative; JSON Schemas are informational |
| **Offline-by-default** | No network access; remote `$ref` requires explicit allowlist |
| **Deterministic** | Same input → byte-identical canonical output and fingerprint |
| **Public receipts** | Suite + harness + leaderboards published and reproducible |

## Repository Structure

```
/
├── oas-torture-suite/    # Test suite artifact
│   ├── rules/            # Rule catalog by OAS version
│   ├── cases/            # Test cases (PASS/FAIL with expectations)
│   ├── harness/          # Test runner + adapters
│   └── corpora/          # Real-world corpus scripts (APIs.guru)
│
├── oas-verify/           # Validator artifact (Rust)
│   ├── src/
│   │   ├── parse/        # YAML/JSON → internal model
│   │   ├── normalize/    # Lossless normalization
│   │   ├── ref_resolve/  # $ref resolution (local first)
│   │   ├── rules/        # Normative rule engine
│   │   ├── canonicalize/ # Deterministic JSON output
│   │   ├── fingerprint/  # Stable hashes
│   │   └── report/       # JSON/text/SARIF formats
│   └── cli.rs            # CLI entry point
│
├── scripts/              # Utility scripts
│   ├── fetch-corpus-samples.sh    # Download APIs.guru specs
│   ├── normalize-corpus.sh        # Deduplicate corpus
│   └── corpus-benchmark.sh        # Run corpus benchmarks
│
├── corpus/               # Real-world OpenAPI specs (gitignored except metadata)
│   ├── metadata.json     # Corpus metadata
│   └── duplicates.json   # Duplicate detection report
│
└── reports/              # Benchmark and test reports
    └── nightly/          # Nightly CI results
        ├── summary.json  # Torture Suite results
        ├── perf.json     # Performance benchmarks
        └── corpus.json   # Corpus validation results
```

## Quick Start (Future)

```bash
# Validate an OpenAPI document
oas-verify verify openapi.yaml

# Canonical form (deterministic)
oas-verify canon openapi.yaml > canon.json

# Fingerprint (for diffs)
oas-verify fingerprint openapi.yaml

# Run Torture Suite
oas-verify suite --suite-path ../oas-torture-suite
```

## What "Standards-Compliant" Means

We define compliance by:
1. **Torture Suite pass rate** — % of test cases passed
2. **Rule catalog coverage** — % of implemented normative MUST/SHALL rules
3. **Corpus validation** — % of real-world specs from APIs.guru that pass validation

The Rule Catalog is extracted from the OpenAPI Specification text with stable IDs (e.g., `OAS31.STRUCT.MISSING_INFO`).

### Normative Rules vs. Informational Schema Checks

We distinguish between two sources of truth:

#### Normative Spec Text (Authoritative)

The OpenAPI Specification prose is the **source of truth**. When the spec says:

> OAS 3.1 §4.8.1: "The root object MUST contain a field named 'openapi'"

That's a **normative requirement**. Our validator enforces this via rule `OAS31.STRUCT.MISSING_OPENAPI`.

**How we extract rules:**
1. Read spec section-by-section
2. Extract MUST/SHALL/SHOULD requirements
3. Assign stable rule ID (e.g., `OAS31.OPERATION.RESPONSES_REQUIRED`)
4. Write PASS/FAIL test cases with spec citations
5. Implement rule in validator

#### JSON Schema (Informational)

OpenAPI provides JSON Schemas for validation, but these are **informational**. They may:
- Validate syntax (e.g., "paths must be an object")
- Miss semantic requirements (e.g., "operationId must be unique")
- Conflict with the prose spec

**Example:** The JSON Schema says `paths` is required, but doesn't validate that `paths` must be an object. Our rule engine enforces both.

**Our approach:**
- Run JSON Schema validation as a **baseline check** (fast, catches basic errors)
- Run normative rule engine as **authoritative** (complete, spec-text-driven)
- Report both, but rule engine errors are definitive

#### Why This Matters

Many validators rely solely on JSON Schema validation. This creates gaps:

| Validator Type | Checks JSON Schema | Checks Spec Text | Example Gap |
|----------------|-------------------|------------------|-------------|
| Schema-only | ✓ | ✗ | Misses `operationId` uniqueness |
| Hybrid | ✓ | ✓ | Catches both syntax and semantics |

**oas-verify** is hybrid: Schema validation for speed + normative rules for correctness.

## Nightly Benchmarks

Three automated nightly workflows track validator health:

### Latest Results

| Benchmark | Result | Details |
|-----------|--------|---------|
| **Torture Suite** | View [summary.json](reports/nightly/summary.json) | Pass rate, test counts |
| **Performance** | View [perf.json](reports/nightly/perf.json) | Mean exec time, std dev |
| **Corpus** | View [corpus.json](reports/nightly/corpus.json) | Real-world spec validation |

### Workflow Details

#### 1. Torture Suite Run (`nightly` job)
- Runs full test suite against latest oas-verify
- Generates `reports/nightly/summary.json` with pass/fail counts
- Commits results with run metadata (date, SHA, run ID)
- Uploads artifacts (summary, failures, junit)

#### 2. Performance Benchmarks (`benchmark` job)
- Uses [hyperfine](https://github.com/sharkdp/hyperfine) for microbenchmarking
- Measures verify, canon, and fingerprint commands
- 10 runs with 3 warmup iterations per command
- Generates `reports/nightly/perf.json` with mean/stddev
- Tracks performance over time

#### 3. Corpus Validation (`corpus` job)
- Fetches 100 real-world specs from [APIs.guru](https://apis.guru)
- Deduplicates by content hash
- Validates all specs with oas-verify
- Generates `reports/nightly/corpus.json` with error frequencies
- Tracks real-world spec compatibility

See [`.github/workflows/nightly.yml`](.github/workflows/nightly.yml) for implementation.

### Historical Data

All nightly runs are committed to `reports/nightly/`, providing historical tracking:
- `summary.json` — Torture Suite results over time
- `perf.json` — Performance trends
- `corpus.json` — Real-world spec compatibility trends

## Roadmap Phases

| Phase | Focus |
|-------|-------|
| 1 | OSS foundation: Suite v0.1 + oas-verify passing 100% |
| 2 | Compatibility diffs + policy gates (OSS) |
| 3 | Attestations (bridge to enterprise) |
| 4 | Runtime conformance & drift (open-core) |
| 5 | Workflow/tool verification (Arazzo) |
| 6 | Agent platform integration |

## Documentation

- [SPEC.md](SPEC.md) — Detailed project specification
- [RFC.md](RFC.md) — Normative requirements and design decisions
- [TODO.md](TODO.md) — Execution plan with atomic tasks
- [ROADMAP.md](ROADMAP.md) — Project phases from v0.1 to agent integration
- [WHY_AGENTS_CARE.md](WHY_AGENTS_CARE.md) — Tool reliability for AI agent workflows
- [RULE_ID_FORMAT.md](RULE_ID_FORMAT.md) — Rule ID format specification (OAS31.AREA.NAME)
- [SECURITY.md](SECURITY.md) — Security policy and model
- [OAS_VERSION_TARGET.md](OAS_VERSION_TARGET.md) — OAS version support policy (v0.1 = OAS 3.1 only)
- [STANDARDS_COMPLIANCE.md](STANDARDS_COMPLIANCE.md) — What "standards-compliant" means here
- [CONTRIBUTING.md](CONTRIBUTING.md) — How to contribute (add rule → add tests → implement → green)

### oas-verify Documentation

- [Migrating 3.0 to 3.1](oas-verify/docs/migrating-3.0-to-3.1.md) — OAS 3.0 → 3.1 migration guide
- [How to Add Rules](oas-verify/docs/how-to-add-rule.md) — 5-step guide for adding validation rules
- [How to Add Test Cases](oas-verify/docs/how-to-add-test-case.md) — Test case creation guide

## License

Apache-2.0 — See [LICENSE](LICENSE) for details.

**Why Apache-2.0:** Patent protection clause, broad corporate compatibility, and industry standard for developer tools.
