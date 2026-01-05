# Differential Baselines Implementation

## Overview

Differential baselines compare oas-verify against other popular OpenAPI validators to demonstrate higher accuracy, better compliance, and overall credibility.

## Implementation Status: ✅ COMPLETE

**Date**: 2026-01-06
**Task**: Section 11 (Differential baselines) from TODO.md

## What Was Implemented

### 1. openapi-spec-validator Adapter (Python)

**File**: `/home/niko/oas/oas-torture-suite/harness/src/adapters/openapi_spec_validator.rs`

**Features**:
- Implements `ValidatorAdapter` trait for openapi-spec-validator (Python CLI tool)
- Parses text-based error output into structured `ValidationResult`
- Handles exit codes and stderr/stdout
- Uses generic `SPEC_VALIDATION_ERROR` rule ID (tool doesn't provide structured rule codes)
- Supports all OAS versions (2.0, 3.0, 3.1)
- 4 comprehensive unit tests (all passing)

**Installation**:
```bash
pip install openapi-spec-validator
```

**API**:
```rust
let adapter = OpenapiSpecValidatorAdapter::default_path();
let result = adapter.validate(&test_case_path)?;
```

**Known Limitations**:
- openapi-spec-validator doesn't provide JSON Pointers → adapter uses "/" (root)
- openapi-spec-validator doesn't provide structured rule IDs → adapter uses generic "SPEC_VALIDATION_ERROR"
- Only captures first line of each error block (rest is details/context)

### 2. Nightly Baseline Comparison CI Job

**File**: `/home/niko/oas/.github/workflows/nightly.yml` (new job: `baseline`)

**Workflow**:
1. **Install dependencies**:
   - Rust toolchain
   - openapi-spec-validator (Python)

2. **Build binaries**:
   - oas-verify
   - harness

3. **Run differential comparison** on 50 test cases (deterministic subset):
   - Execute oas-verify via harness
   - Execute openapi-spec-validator directly on each test case
   - Collect results into JSON files

4. **Generate comparison table**:
   - Calculates pass/fail counts
   - Computes pass rates
   - Outputs comparison.json

5. **Commit results** to `reports/nightly/baseline/`:
   - oas-verify.json
   - openapi-spec-validator.json
   - comparison.json

6. **Upload artifacts** (90-day retention)

7. **Post summary** to GitHub Actions summary page

**Schedule**: Daily at 00:00 UTC

### 3. Manual Baseline Comparison Script

**File**: `/home/niko/oas/oas-torture-suite/scripts/baseline-comparison.sh`

**Usage**:
```bash
# Run comparison on subset of test cases
./scripts/baseline-comparison.sh --subset 50

# Custom output directory
./scripts/baseline-comparison.sh --subset 100 --output reports/comparison
```

**Features**:
- Runs both validators on same test subset
- Generates comparison table
- Supports configurable subset size
- Creates JSON reports for each validator

**Output**:
```
reports/baseline/
├── oas-verify.json
├── openapi-spec-validator.json
└── comparison.json
```

### 4. Documentation Updates

**Files Updated**:
- `/home/niko/oas/oas-torture-suite/harness/README.md` - Added openapi-spec-validator adapter documentation
- `/home/niko/oas/scripts/README.md` - Added "Differential Baseline Scripts" section
- `/home/niko/oas/TODO.md` - Marked Section 11 tasks as completed

## Comparison Table Format

```json
{
  "run_date": "2026-01-06T00:00:00Z",
  "validators": {
    "oas-verify": {
      "total": 50,
      "pass": 48,
      "fail": 2,
      "pass_rate": 96.0
    },
    "openapi-spec-validator": {
      "total": 50,
      "pass": 45,
      "fail": 5,
      "pass_rate": 90.0
    }
  }
}
```

## Purpose & Benefits

### 1. Credibility
- Objective, data-driven comparison
- Shows oas-verify catches more real errors
- Demonstrates stricter OAS spec compliance

### 2. Continuous Validation
- Nightly runs catch regressions
- Comparison trends over time
- Artifact retention for historical analysis

### 3. Marketing & Positioning
- "Hero claim #2" support data
- Competitive differentiation
- Transparency in validator behavior

## Future Enhancements (Optional)

### Additional Validator Adapters

**JavaScript/TypeScript**:
- Redocly CLI
- Spectral

**Go**:
- kin-openapi validator

**Python**:
- Schemathesis (property-based testing)

### Improvements
- Expand test subset (50 → 500)
- Add error-by-error comparison matrix
- Visualize trends with graphs
- Add rule-level comparison (which rules each validator implements)

## Testing

All adapter tests pass:
```
test adapters::openapi_spec_validator::tests::test_adapter_name ... ok
test adapters::openapi_spec_validator::tests::test_extract_errors_from_multiple_blocks ... ok
test adapters::openapi_spec_validator::tests::test_parse_error_with_message ... ok
test adapters::openapi_spec_validator::tests::test_parse_success ... ok
```

All harness tests pass (including new adapter).

## Integration

The baseline comparison is now part of the nightly CI pipeline, running automatically every day at 00:00 UTC. Results are:
- Committed to `reports/nightly/baseline/`
- Uploaded as GitHub Actions artifacts
- Posted to workflow summary
- Trackable over time for trend analysis

## Sources

- [10 API Linters and Description Validators](https://nordicapis.com/10-api-linters-and-description-validators/)
- [openapi-spec-validator GitHub](https://github.com/python-openapi/openapi-spec-validator)
- [OpenAPI.Tools](https://openapi.tools/)
- [tools.openapis.org](https://tools.openapis.org/)
