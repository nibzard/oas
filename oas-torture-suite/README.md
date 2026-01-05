# OAS Torture Suite

A public, versioned conformance test battery for OpenAPI documents.

## Overview

The Torture Suite provides:
- **Rule Catalog** — Stable normative requirements with Rule IDs (OAS31.AREA.NAME)
- **Test Cases** — PASS/FAIL tests with expected outcomes
- **Harness** — Test runner with adapter interface for any validator
- **Leaderboards** — Public compliance tracking

## Quick Start

```bash
# Run all tests
harness run

# Filter by OAS version
harness run --oas 3.1

# Filter by category
harness run --category structure

# Filter by rule
harness run --rule OAS31.STRUCT.MISSING_INFO
```

## Directory Structure

```
oas-torture-suite/
├── rules/           # Rule catalog by OAS version
├── cases/           # Test cases (openapi.yaml, expect.json, rationale.md, tags.json)
├── harness/         # Test runner + adapters
├── corpora/         # Real-world corpus scripts
└── reports/         # Test execution outputs
```

## Adding a Test Case

See [CONTRIBUTING.md](../CONTRIBUTING.md) for the "add rule → add tests → implement → green" workflow.

## License

Apache-2.0 — See [LICENSE](../LICENSE)
