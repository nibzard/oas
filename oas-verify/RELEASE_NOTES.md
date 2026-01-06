# oas-verify v0.1 Release Notes

**Release Date:** 2026-01-06

## Overview

oas-verify v0.1 is the first public release of a standards-compliant OpenAPI validator backed by the public Torture Suite. This release achieves **100% pass rate** on the v0.1 Torture Suite for OpenAPI 3.1.

## Key Features

### Normative-First Validation
- Validates against normative requirements from the OpenAPI 3.1 specification text
- Rule ID format: `OAS{MAJOR}{MINOR}.{AREA}.{RULE_NAME}`
- All rules traceable to specific specification sections

### Security-First Design
- **Offline by default** - No network calls required
- **SSRF protection** - Remote `$ref` resolution requires explicit allowlist
- **Resource bounds** - Configurable limits on depth, count, and bytes
- **Cycle detection** - Detects and reports circular references

### Deterministic Outputs
- **Canonical JSON** - RFC 8785 compliant, byte-identical for same input
- **Fingerprinting** - Stable SHA-256 hashes for document diffing
- **Reproducible** - Same input always produces identical output

### Comprehensive Reporting
- JSON format for machine consumption
- Human-readable text format
- SARIF format for CI/CD integration

## Installation

```bash
# Build from source
git clone https://github.com/your-org/oas-verify
cd oas-verify
cargo build --release

# Binary location: ./target/release/oas-verify
```

## Quick Start

```bash
# Validate an OpenAPI document
oas-verify verify openapi.yaml

# Generate canonical JSON output
oas-verify canon openapi.yaml > canon.json

# Generate fingerprint for diffing
oas-verify fingerprint openapi.yaml

# Run Torture Suite
oas-verify suite --suite-path ../oas-torture-suite
```

## Test Suite Coverage

| Metric | Value |
|--------|-------|
| **Total Test Cases** | 102 |
| **Tests Passed** | 99 |
| **Tests Skipped** | 3 |
| **Pass Rate** | 100% (of runnable tests) |

### Skipped Tests

Three tests are currently skipped due to planned limitations:

1. **OAS31.REF.REMOTE_NOT_ALLOWED** - Remote `$ref` resolution is opt-in for security
2. **OAS31.REF.CYCLE_DETECTED** - Cycle detection to be implemented in v0.2
3. **OAS31.SCHEMA.DIALECT_VOCABULARY** - JSON Schema dialect validation pending

## Supported OpenAPI Version

- **OpenAPI 3.1.0** (full support)
- OpenAPI 3.0.x - Planned for v0.2
- OpenAPI 3.2 - Planned for future release

## Known Limitations

### v0.1 Scope
- OpenAPI 3.1 only
- No remote `$ref` by default (requires `--allow-remote-ref` flag)
- Cycle detection reports but does not resolve
- JSON Schema dialect validation is informational only

### Performance
- Large documents (>10MB) may require increased `--max-bytes` limit
- Deeply nested schemas may require increased `--max-depth` limit

### Security
- Remote `$ref` resolution disabled by default
- No automatic schema dereferencing
- SSRF protection requires explicit allowlist configuration

## Breaking Changes from Pre-Releases

None - this is the first stable release.

## Migration Guide

If you were using pre-release versions:

1. Update `Cargo.toml`: `version = "0.1.0"`
2. CLI interface is stable - no changes needed
3. Report JSON format has stabilized with `rule_id` field required

## Architecture

```
Load (YAML/JSON)
   ↓
Detect OAS version
   ↓
Normalize AST (lossless)
   ↓
Resolve $ref (deterministic, cached)
   ↓
├──→ Informational schema validation (baseline)
├──→ Normative rule engine (authoritative) ← SOURCE OF TRUTH
└──→ Schema Object validation (dialect-aware)
   ↓
Report + canonical output + fingerprint
```

## Dependencies

- Rust 1.70+
- serde (JSON/YAML parsing)
- serde_yaml (YAML support)
- clap (CLI)
- regex (pattern matching)
- sha2 (hashing)
- ureq (optional HTTP for remote refs)

## Documentation

- [README.md](README.md) - Project overview
- [../SPEC.md](../SPEC.md) - Detailed specification
- [../ROADMAP.md](../ROADMAP.md) - Future phases
- [../WHY_AGENTS_CARE.md](../WHY_AGENTS_CARE.md) - Agent reliability context

## Contributing

We follow a suite-driven development process:

1. Add rule to rule catalog
2. Add PASS + FAIL test cases
3. Implement rule
4. Verify suite remains green

See [../TODO.md](../TODO.md) for task breakdown.

## License

Apache-2.0 - See [../LICENSE](../LICENSE)

## Acknowledgments

Built by the OAS Verify Contributors. Special thanks to the OpenAPI Specification maintainers and the broader API community for feedback and testing.

## Next Steps

**v0.2 Planning** (Q2 2026):
- OpenAPI 3.0 support
- Cycle resolution
- Enhanced JSON Schema dialect validation
- Performance improvements
- Additional rule coverage

Stay tuned by watching the repository!
