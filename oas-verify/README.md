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

# Detect schema drift from traffic logs
oas-verify drift-detect --spec openapi.yaml --traffic-log traffic.log --output drift.json

# Deployment gate: fail if any drift detected
oas-verify drift-detect --spec openapi.yaml --traffic-log traffic.log --output drift.json --drift-threshold 0

# Install git pre-commit hook for automatic validation
oas-verify install-hook

# Uninstall git hooks
oas-verify uninstall-hook
```

## Schema Drift Detection

Detect when your actual API behavior deviates from the OpenAPI specification:

```bash
# Basic drift detection
oas-verify drift-detect \
  --spec openapi.yaml \
  --traffic-log traffic.log \
  --output drift-report.json

# Deployment gate: fail if ANY drift detected
oas-verify drift-detect \
  --spec openapi.yaml \
  --traffic-log traffic.log \
  --output drift-report.json \
  --drift-threshold 0

# Allow some drift before failing
oas-verify drift-detect \
  --spec openapi.yaml \
  --traffic-log traffic.log \
  --output drift-report.json \
  --drift-threshold 5
```

The command exits with code 1 when drift exceeds the threshold, making it ideal for CI/CD deployment gates.

See [examples/ci-cd-deployment-gate.md](../examples/ci-cd-deployment-gate.md) for CI/CD integration examples.

## Git Hooks

oas-verify can install git hooks to automatically validate OpenAPI specs before commits:

```bash
# Install pre-commit hook (validates YAML files)
oas-verify install-hook --spec-pattern "**/*.yaml"

# Install with custom spec pattern
oas-verify install-hook --spec-pattern "specs/**/*.yaml"

# Install both pre-commit and pre-push hooks
oas-verify install-hook --hook-type all

# Uninstall hooks
oas-verify uninstall-hook --hook-type all
```

The hook validates any staged OpenAPI spec files and blocks commits that fail validation.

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
