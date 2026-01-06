# oas-verify

Standards-compliant OpenAPI validator backed by the Torture Suite.

## Overview

oas-verify validates OpenAPI documents against normative requirements from the specification text. It aims to pass 100% of the public Torture Suite.

## Installation

```bash
# Build from source
cargo build --release

# Binary will be at: ./target/release/oas-verify
```

## Quick Start

```bash
# Validate an OpenAPI document
oas-verify verify openapi.yaml

# Canonical output (RFC 8785)
oas-verify canon openapi.yaml > canon.json

# Generate fingerprint
oas-verify fingerprint openapi.yaml

# Run Torture Suite
oas-verify suite --suite-path ../oas-torture-suite

# Watch spec for changes and re-validate
oas-verify watch openapi.yaml

# Watch with Torture Suite on each change
oas-verify watch --run-suite openapi.yaml

# Watch and exit on error
oas-verify watch --fail-on-error openapi.yaml
```

## Project Structure

```
oas-verify/
├── src/
│   ├── parse/          # YAML/JSON → internal model
│   ├── normalize/      # Lossless normalization
│   ├── ref_resolve/    # $ref resolution
│   ├── rules/          # Normative rule engine
│   ├── canonicalize/   # Deterministic JSON output
│   ├── fingerprint/    # Stable hashes
│   └── report/         # JSON/text/SARIF formats
└── Cargo.toml
```

## Development

```bash
# Run tests
cargo test

# Check code
cargo fmt
cargo clippy

# Build release
cargo build --release
```

## License

Apache-2.0 — See [LICENSE](../LICENSE)
