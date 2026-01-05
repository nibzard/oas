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
# Build the harness
cd harness && cargo build --release

# Run all tests
cargo run --release -- run

# Filter by OAS version
cargo run --release -- run --oas 3.1

# Filter by category
cargo run --release -- run --category structure

# Filter by rule
cargo run --release -- run --rule OAS31.STRUCT.MISSING_INFO
```

## How to Run the Suite

The harness discovers test cases and runs validators against them.

### Building

```bash
cd harness
cargo build --release
```

### Running Tests

```bash
# From harness directory, run all tests
cargo run --release -- run ../cases

# Filter by OAS version
cargo run --release -- run ../cases --oas 3.1

# Filter by category
cargo run --release -- run ../cases --category refs

# Filter by specific rule
cargo run --release -- run ../cases --rule OAS31.REF.CYCLE_DETECTED
```

### Output

Results written to `reports/`:
- `summary.json` — pass/fail counts, filter metadata
- `failures.json` — detailed failure breakdown with expected vs observed errors

## Directory Structure

```
oas-torture-suite/
├── rules/           # Rule catalog by OAS version
├── cases/           # Test cases (openapi.yaml, expect.json, rationale.md, tags.json)
├── harness/         # Test runner + adapters
├── corpora/         # Real-world corpus scripts
└── reports/         # Test execution outputs
```

## How to Add a Test

### 1. Copy the Template

```bash
mkdir cases/oas31/structure/YOUR_TEST_ID
cp CASE_TEMPLATE/* cases/oas31/structure/YOUR_TEST_ID/
```

### 2. Edit Files

**`openapi.yaml`** — The OpenAPI document to test (or `openapi.json`)

```yaml
openapi: 3.1.0
info:
  title: Test Case
  version: 1.0.0
paths: {}
```

**`expect.json`** — Expected validation result

```json
{
  "outcome": "FAIL",
  "errors": [
    {
      "rule_id": "OAS31.STRUCT.MISSING_INFO",
      "json_pointer": "#/info",
      "level": "ERROR"
    }
  ]
}
```

See `expect.schema.json` for full schema.

**`rationale.md`** — Document why this test exists

```markdown
# Test Case Rationale

## Purpose
Verify that missing `info.title` is caught.

## Scenario
OpenAPI document with empty `info` object.

## Expected Behavior
- **Outcome**: FAIL
- **Why**: OAS 3.1 spec requires `info.title`

## Related Rules
- Rule ID: OAS31.STRUCT.MISSING_INFO
- Spec reference: https://spec.openapis.org/oas/v3.1.0.html#info-object
```

**`tags.json`** — Metadata for filtering

```json
{
  "rules": ["OAS31.STRUCT.MISSING_INFO"],
  "oas_version": "3.1",
  "category": "structure",
  "tags": ["minimal", "smoke"]
}
```

### 3. Verify Structure

Harness auto-discovers any directory containing:
- `openapi.yaml` OR `openapi.json`
- `expect.json`
- `rationale.md`
- `tags.json`

### 4. Run Test

```bash
cargo run --release -- run ../cases --rule OAS31.STRUCT.MISSING_INFO
```

## License

Apache-2.0 — See [LICENSE](../LICENSE)
