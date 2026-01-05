# Torture Suite Harness

Test runner and adapter interface for the OAS Torture Suite.

## Overview

The harness executes test cases against validators and produces standardized reports.

## Running Tests

```bash
# Run all tests
harness run

# Filter by OAS version
harness run --oas 3.1

# Filter by category
harness run --category structure

# Filter by rule ID
harness run --rule OAS31.STRUCT.MISSING_INFO

# Fail fast on first mismatch
harness run --fail-fast

# Update expectations (guarded)
harness run --update-expect --i-know-what-im-doing
```

## Output Formats

- `summary.json` — Pass/fail counts and suite metadata
- `failures.json` — Detailed mismatches with diffs
- `junit.xml` — CI-compatible test results

## Validator Adapter Contract

### Purpose

The `ValidatorAdapter` trait provides a standardized interface for running different OpenAPI validators against Torture Suite test cases. Each adapter wraps a specific validator (CLI, library, or service) and normalizes its output to the suite's expected format.

### The ValidatorAdapter Trait

```rust
pub trait ValidatorAdapter: Send + Sync {
    /// Run the validator on an OpenAPI file
    fn validate(&self, openapi_path: &Path) -> Result<ValidationResult, AdapterError>;

    /// Get the name of this validator
    fn name(&self) -> &str;
}
```

#### Required Methods

**`validate(&self, openapi_path: &Path) -> Result<ValidationResult, AdapterError>`**

- **Input**: Absolute path to a test case's `openapi.yaml`
- **Output**: `ValidationResult` struct with normalized validation output
- **Errors**: `AdapterError` if validator execution or parsing fails

**`name(&self) -> &str`**

- **Output**: Validator identifier (used in reports, must be stable)

### Data Structures

#### ValidationResult

```rust
pub struct ValidationResult {
    /// Whether validation passed (no errors)
    pub passed: bool,
    /// List of validation errors
    pub errors: Vec<ValidationError>,
}
```

- `passed`: `true` if validator found no issues, `false` otherwise
- `errors`: Empty when `passed=true`, populated when `passed=false`

#### ValidationError

```rust
pub struct ValidationError {
    /// Rule ID that was violated
    pub rule_id: String,
    /// Error level (error, warning, etc.)
    pub level: String,
    /// JSON pointer to the invalid location
    pub json_pointer: String,
    /// Human-readable error message
    pub message: String,
}
```

**Field requirements:**

- `rule_id`: OAS rule identifier (e.g., `OAS31.STRUCT.MISSING_INFO`) or validator-specific rule code
- `level`: Error severity, typically `"ERROR"` or `"WARNING"`
- `json_pointer`: RFC 6901 JSON Pointer to the invalid node in the OpenAPI document
- `message`: Human-readable description of the issue

#### AdapterError

```rust
pub enum AdapterError {
    ExecutionFailed(String),
    ParseError(String),
    IoError(std::io::Error),
}
```

- **ExecutionFailed**: Validator binary crashed, timed out, or returned non-zero exit
- **ParseError**: Validator output could not be parsed as expected JSON
- **IoError**: File system errors reading test cases or writing temp files

### Implementing a New Adapter

#### Step 1: Create Adapter Module

Add to `adapters/your_validator.rs`:

```rust
use std::path::Path;
use std::process::Command;
use crate::adapters::ValidatorAdapter;
use crate::adapters::validator::{ValidationResult, AdapterError, ValidationError};

pub struct YourValidatorAdapter {
    binary_path: String,
    extra_args: Vec<String>,
}

impl YourValidatorAdapter {
    pub fn new(binary_path: String, extra_args: Vec<String>) -> Self {
        Self { binary_path, extra_args }
    }
}

impl ValidatorAdapter for YourValidatorAdapter {
    fn validate(&self, openapi_path: &Path) -> Result<ValidationResult, AdapterError> {
        // 1. Run validator CLI
        let output = Command::new(&self.binary_path)
            .arg("validate")
            .arg(openapi_path)
            .output()
            .map_err(|e| AdapterError::ExecutionFailed(format!("Failed: {}", e)))?;

        // 2. Parse validator output
        let raw_output = std::str::from_utf8(&output.stdout).unwrap();
        let validator_report: YourReportType = serde_json::from_str(raw_output)
            .map_err(|e| AdapterError::ParseError(format!("JSON error: {}", e)))?;

        // 3. Normalize to ValidationResult
        Ok(normalize_report(validator_report))
    }

    fn name(&self) -> &str {
        "your-validator-name"
    }
}

fn normalize_report(report: YourReportType) -> ValidationResult {
    ValidationResult {
        passed: report.is_valid,
        errors: report.errors.into_iter().map(|err| ValidationError {
            rule_id: err.rule_code,
            level: err.severity.to_uppercase(),
            json_pointer: err.path,
            message: err.message,
        }).collect(),
    }
}
```

#### Step 2: Register Adapter

Add to `adapters/mod.rs`:

```rust
pub mod your_validator;

pub use your_validator::YourValidatorAdapter;
```

#### Step 3: Wire to CLI

Update harness main to instantiate and use your adapter.

### Input/Output Format Expectations

#### Test Case Structure

Each test case directory contains:

```
cases/OAS31.RULE.NAME/
├── openapi.yaml       # Input: OpenAPI doc to validate
├── expect.json        # Expected: ValidationResult from validator
├── rationale.md       # Why this case exists
└── tags.json          # Category/version/tags metadata
```

#### Adapter Execution Flow

1. Harness calls `adapter.validate(&test_case_path)`
2. Adapter executes validator on `openapi.yaml`
3. Adapter parses validator output (JSON, text, etc.)
4. Adapter normalizes to `ValidationResult`
5. Harness compares `ValidationResult` against `expect.json`

#### Validation Matching Rules

- **PASS cases**: `expect.json` has `outcome: "PASS"` — adapter must return `passed: true`
- **FAIL cases**: `expect.json` has `outcome: "FAIL"` with error expectations
  - Exact match on `rule_id`, `level`, `json_pointer`
  - `message` may use `message_contains` for substring matching

### Error Handling Requirements

1. **Validator crashes**: Return `AdapterError::ExecutionFailed`
2. **Invalid output**: Return `AdapterError::ParseError` with details
3. **Timeout**: Implement timeout logic, return `ExecutionFailed`
4. **Missing dependencies**: Fail fast with clear error in `ExecutionFailed`

### Example: oas-verify Adapter

See `adapters/oas_verify.rs` for a complete reference implementation:

- Executes `oas-verify verify` CLI
- Parses `--output` JSON report
- Normalizes `OasVerifyReport` → `ValidationResult`
- Handles exit codes and JSON parse errors

### Example: openapi-spec-validator Adapter

See `adapters/openapi_spec_validator.rs` for a Python-based validator implementation:

- Executes `openapi-spec-validator` CLI (Python package)
- Parses text-based error output
- Normalizes freeform error messages → `ValidationResult`
- Uses generic `SPEC_VALIDATION_ERROR` rule ID (tool doesn't provide rule codes)
- Installation: `pip install openapi-spec-validator`

Note: openapi-spec-validator doesn't provide JSON Pointers or structured rule IDs, so the adapter uses:
- `rule_id`: `"SPEC_VALIDATION_ERROR"` (generic)
- `json_pointer`: `"/"` (root, as location info isn't available)
- `message`: Raw error message from the tool

### Example: IBM OpenAPI Validator Adapter

See `adapters/ibm_openapi_validator.rs` for a JavaScript/Node.js-based validator implementation:

- Executes `lint-openapi` CLI (npm package: `ibm-openapi-validator`)
- Parses structured JSON output with `-j` flag
- Normalizes IBM's severity levels (error/warning/info/hint) → ValidationResult
- Converts IBM path arrays to JSON Pointers (RFC 6901)
- Installation: `npm install -g ibm-openapi-validator`

#### IBM Validator Output Format

```json
{
  "error": {
    "results": [
      {
        "message": "Path contains two or more consecutive path parameter references",
        "path": ["paths", "/v1/clouds/{cloud_id}/{region_id}"],
        "rule": "ibm-no-consecutive-path-parameter-segments",
        "line": 332
      }
    ]
  },
  "warning": {
    "results": [...]
  },
  "info": {
    "results": []
  },
  "hint": {
    "results": []
  }
}
```

#### Adapter Normalization

- `rule_id`: IBM rule identifier (e.g., `ibm-no-consecutive-path-parameter-segments`)
- `json_pointer`: Converted from path array → `#/paths/~1v1~1clouds~1%7Bcloud_id%7D~1%7Bregion_id%7D`
- `level`: Maps IBM severity → `error`/`warning`/`info`/`info` (hint→info)
- `message`: Preserved verbatim from IBM output

#### Pass/Fail Logic

Validation passes if `error.results` is empty (warnings don't cause failure).

### Example: Redocly CLI Adapter

See `adapters/redocly.rs` for a Go-based validator implementation:

- Executes `redocly lint` CLI (binary)
- Parses structured JSON output with `--format json` flag
- Normalizes Redocly's severity levels (error/warn) → ValidationResult
- Uses JSON Pointers directly from Redocly output (already RFC 6901 compliant)
- Installation: Download from [https://redocly.com/docs/cli-usage/installation/](https://redocly.com/docs/cli-usage/installation/)

#### Redocly CLI Output Format

```json
{
  "totals": {
    "errors": 2,
    "warnings": 1,
    "ignored": 0
  },
  "version": "1.7.0",
  "problems": [
    {
      "ruleId": "spec",
      "severity": "error",
      "message": "Property 'operationIds' is not expected here.",
      "suggest": ["operationId"],
      "location": [
        {
          "source": {"ref": "openapi.yaml"},
          "pointer": "#/paths/~1users/get/operationIds"
        }
      ]
    }
  ]
}
```

#### Adapter Normalization

- `rule_id`: Redocly rule identifier (e.g., `spec`, `operation-operationId`)
- `json_pointer`: Used directly from Redocly (already RFC 6901 compliant)
- `level`: Maps Redocly severity → `error`/`warning`/`info` (warn→warning)
- `message`: Preserved verbatim from Redocly output

#### Pass/Fail Logic

Validation passes if `totals.errors == 0` (warnings don't cause failure).

### Common Patterns

#### CLI-based Validators

```rust
let output = Command::new(&self.binary_path)
    .args(&self.extra_args)
    .arg(openapi_path)
    .output()?;
```

#### JSON Output Parsing

```rust
#[derive(Deserialize)]
struct VendorReport {
    valid: bool,
    violations: Vec<VendorError>,
}
```

#### Path Normalization

Convert vendor-specific paths to JSON Pointers:

```rust
fn to_json_pointer(vendor_path: &str) -> String {
    vendor_path.replace("$.", "#/")
                .replace("[", "/")
                .replace("]", "")
}
```

#### Rule ID Mapping

Map vendor codes to OAS rule IDs:

```rust
fn normalize_rule_id(vendor_code: &str) -> String {
    match vendor_code {
        "no-info" => "OAS31.STRUCT.MISSING_INFO",
        code => format!("VENDOR.{}", code),
    }
}
```

## Development

```bash
# Build harness
cargo build --release

# Run harness tests
cargo test

# Test adapter integration
harness run --validator oas-verify --rule OAS31.STRUCT.MISSING_INFO
```

## License

Apache-2.0 — See [LICENSE](../../LICENSE)
