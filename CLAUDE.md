# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Context

Building a standards-compliant OpenAPI validator backed by a public Torture Suite.

Two OSS artifacts:
- `oas-torture-suite/` — versioned conformance test battery (rules, cases, harness)
- `oas-verify/` — Rust validator that aims to pass 100% of the suite

**Hero claim**: Most standards-compliant OpenAPI validator, backed by a public Torture Suite (objective, reproducible, versioned).

## Key Design Principles

| Principle | Description |
|-----------|-------------|
| **Normative-first** | OpenAPI spec text (MUST/SHALL) drives correctness; JSON Schemas are informational |
| **Offline-by-default** | No network; remote `$ref` requires explicit allowlist |
| **Deterministic** | Same input → byte-identical canon.json and fingerprint.json |
| **Public receipts** | Suite + harness + leaderboards published and reproducible |

## Rule ID Format

```
OAS{MAJOR}{MINOR}.{AREA}.{RULE_NAME}
```

Examples: `OAS31.STRUCT.MISSING_INFO`, `OAS31.REF.CYCLE_DETECTED`

## Development Process

**Suite-driven**: Add rule → add tests (PASS + FAIL) → implement → green

The Torture Suite is the "gold oracle" — validator changes only accepted if suite remains green.

## Architecture

### Validation Pipeline (oas-verify)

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

### Two Artifacts

**oas-torture-suite/** — Independent test battery
- `rules/` — Rule catalog by OAS version (YAML)
- `cases/` — Test cases with openapi.yaml, expect.json, rationale.md, tags.json
- `harness/` — Test runner + adapters for other validators

**oas-verify/** — Rust validator
- `src/parse/` — YAML/JSON → internal model
- `src/normalize/` — Lossless normalization
- `src/ref_resolve/` — $ref resolution (local first, remote behind allowlist)
- `src/rules/` — Normative rule engine
- `src/canonicalize/` — Deterministic JSON (RFC 8785/JCS)
- `src/fingerprint/` — Stable hashes for diffs
- `src/report/` — JSON/text/SARIF formats

## Target OAS Version

OAS 3.1 first (JSON Schema Draft 2020-12 aligned). OAS 3.0 and 3.2 later.

## Commands (oas-verify)

```bash
# Validate and report
oas-verify verify openapi.yaml

# Canonical JSON output
oas-verify canon openapi.yaml > canon.json

# Fingerprint for diffs
oas-verify fingerprint openapi.yaml

# Run Torture Suite
oas-verify suite --suite-path ../oas-torture-suite
```

## Security Policy

- No network by default
- Remote `$ref` requires `--allow-remote-ref <pattern>`
- Cycle detection + bounds (max depth, max count, max bytes)
- SSRF protection if networking enabled

## Documentation

- [SPEC.md](SPEC.md) — Detailed project specification
- [RFC.md](RFC.md) — Normative requirements and design decisions
- [TODO.md](TODO.md) — Execution plan with atomic tasks (owners TL/E1-E6)

## Phase 1 Launch Criteria

- Torture Suite v0.1: rule catalog + ≥100 cases + harness
- oas-verify passes 100% of v0.1 for OAS 3.1 scope
- Public compliance + perf + corpus dashboards
