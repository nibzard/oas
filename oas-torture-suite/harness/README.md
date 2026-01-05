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

## Validator Adapters

To add a validator adapter:

1. Implement the `ValidatorAdapter` trait
2. Add binary path and output parser
3. Register in `adapters/mod.rs`

See `adapters/oas_verify.rs` for reference.

## Development

```bash
# Build harness
cargo build --release

# Run harness tests
cargo test
```

## License

Apache-2.0 — See [LICENSE](../../LICENSE)
