# OAS Verify and OAS Torture Suite

[![Torture Suite](https://img.shields.io/badge/Torture%20Suite-nightly-blue)](reports/nightly/summary.json)
[![Performance](https://img.shields.io/badge/Performance-nightly-green)](reports/nightly/perf.json)
[![Corpus](https://img.shields.io/badge/Corpus-nightly-orange)](reports/nightly/corpus.json)

A standards-compliant OpenAPI validator backed by a public, versioned Torture Suite.

## Overview

This project provides two open-source artifacts:

1. **oas-torture-suite** — A public conformance test battery for OpenAPI documents
2. **oas-verify** — A Rust validator designed to pass 100% of the Torture Suite

### Why This Matters

AI (and humans) can cheaply produce changes, but reliability depends on verification. When verification becomes cheap, automatic, and deterministic, you can safely scale production.

For AI agents, **tool reliability is a first-order constraint for agent reliability**. OpenAPI is the lingua franca for API tool contracts.

## Status

> Draft v0.1 | Target: OAS 3.1 | [SPEC.md](SPEC.md) | [RFC.md](RFC.md) | [TODO.md](TODO.md)

## Hero Claim

**Most standards-compliant OpenAPI validator**, backed by a public Torture Suite (objective, reproducible, versioned).

Secondary leaderboards: fastest validator; parses the most real-world specs.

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
- [RULE_ID_FORMAT.md](RULE_ID_FORMAT.md) — Rule ID format specification (OAS31.AREA.NAME)
- [SECURITY.md](SECURITY.md) — Security policy and model
- [OAS_VERSION_TARGET.md](OAS_VERSION_TARGET.md) — OAS version support policy (v0.1 = OAS 3.1 only)
- [STANDARDS_COMPLIANCE.md](STANDARDS_COMPLIANCE.md) — What "standards-compliant" means here
- [CONTRIBUTING.md](CONTRIBUTING.md) — How to contribute (add rule → add tests → implement → green)

## License

Apache-2.0 — See [LICENSE](LICENSE) for details.

**Why Apache-2.0:** Patent protection clause, broad corporate compatibility, and industry standard for developer tools.
