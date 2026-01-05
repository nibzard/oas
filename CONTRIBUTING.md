# Contributing to OAS Verify and Torture Suite

## Core Workflow: Suite-Driven Development

```
add rule → add tests → implement → green
```

This is the **golden path** for adding features:

1. **Add rule** to Rule Catalog (stable ID, spec ref, description)
2. **Add tests** to Torture Suite (one PASS, one FAIL per rule)
3. **Implement** validation logic in oas-verify
4. **Green**: Run suite → must pass 100%

The Torture Suite is the source of truth. Implementation changes are only accepted if the suite remains green.

---

## Quick Start

### Prerequisites

```bash
# Rust toolchain (for oas-verify)
rustc --version  # 1.70+ recommended

# Clone both repos
git clone https://github.com/your-org/oas-torture-suite.git
git clone https://github.com/your-org/oas-verify.git
```

### Running Tests

```bash
# Run Torture Suite against oas-verify
cd oas-verify
cargo test

# Run suite via harness
./target/release/oas-verify suite --suite-path ../oas-torture-suite
```

---

## Adding a Rule

### 1. Add to Rule Catalog

Edit `oas-torture-suite/rules/oas31.rules.yaml`:

```yaml
- id: OAS31.STRUCT.MISSING_INFO
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#info-object"
  description: The root `info` field is required
  status: active
  tests_pass: 1
  tests_fail: 1
```

### 2. Add Test Cases

Create two test case directories:

**FAIL case** (`oas-torture-suite/cases/structure/OAS31.STRUCT.MISSING_INFO/FAIL/`):

```yaml
# openapi.yaml
openapi: 3.1.0
paths: {}
```

```json
// expect.json
{
  "outcome": "FAIL",
  "errors": [
    {
      "rule_id": "OAS31.STRUCT.MISSING_INFO",
      "level": "ERROR",
      "json_pointer": "#/info"
    }
  ]
}
```

**PASS case** (`oas-torture-suite/cases/structure/OAS31.STRUCT.MISSING_INFO/PASS/`):

```yaml
# openapi.yaml
openapi: 3.1.0
info:
  title: Test API
  version: 1.0.0
paths: {}
```

```json
// expect.json
{
  "outcome": "FAIL",
  "errors": []
}
```

### 3. Implement in oas-verify

Add rule implementation in `oas-verify/src/rules/structure.rs`:

```rust
pub fn check_missing_info(doc: &Node) -> Vec<Issue> {
    if doc.pointer("/info").is_none() {
        vec![Issue {
            rule_id: "OAS31.STRUCT.MISSING_INFO".to_string(),
            level: Level::Error,
            json_pointer: "#/info".to_string(),
            message: "Required field 'info' is missing".to_string(),
        }]
    } else {
        vec![]
    }
}
```

### 4. Verify Green

```bash
# Run specific test
cd oas-torture-suite
harness run --rule OAS31.STRUCT.MISSING_INFO

# Run full suite
harness run

# Expected output: PASS/FAIL ✓
```

---

## Project Structure

### oas-torture-suite/

```
oas-torture-suite/
├── rules/
│   └── oas31.rules.yaml      # Rule catalog
├── cases/
│   ├── 01-structure/         # Structure rules
│   ├── 02-refs/              # $ref rules
│   └── 03-schema/            # Schema rules
├── harness/
│   ├── src/
│   │   ├── runner.rs         # Test runner
│   │   └── adapter.rs        # Validator adapter
│   └── cli.rs                # Harness CLI
└── corpora/
    └── apis-guru/            # Real-world corpus scripts
```

### oas-verify/

```
oas-verify/
├── src/
│   ├── parse/                # YAML/JSON → AST
│   ├── normalize/            # Lossless normalization
│   ├── ref_resolve/          # $ref resolution
│   ├── rules/                # Rule implementations
│   │   ├── mod.rs
│   │   ├── structure.rs
│   │   ├── refs.rs
│   │   └── schema.rs
│   ├── canonicalize/         # RFC 8785 canonicalization
│   ├── fingerprint/          # Stable hashes
│   └── report/               # JSON/text/SARIF output
└── cli.rs                    # Main entry point
```

---

## Development Commands

### oas-verify

```bash
# Build
cargo build --release

# Validate a document
./target/release/oas-verify verify openapi.yaml

# Canonical output
./target/release/oas-verify canon openapi.yaml > canon.json

# Fingerprint
./target/release/oas-verify fingerprint openapi.yaml

# Run suite
./target/release/oas-verify suite --suite-path ../oas-torture-suite
```

### Torture Suite Harness

```bash
# Run all tests
harness run

# Filter by OAS version
harness run --oas 3.1

# Filter by category
harness run --category structure

# Filter by rule
harness run --rule OAS31.STRUCT.MISSING_INFO

# Output formats
harness run --output summary.json
harness run --output failures.json
harness run --output junit.xml
```

---

## PR Guidelines

### Before Submitting

1. **Run tests locally**: Ensure suite passes 100%
2. **Update rule counts**: If adding tests, update `tests_pass`/`tests_fail` in rule catalog
3. **Add rationale**: Each test case should have `rationale.md` explaining the scenario
4. **Check schemas**: Run `case-lint` to verify all required files exist

### PR Description Template

```markdown
## What
- [ ] Adds rule `OAS31.XXX.YYY`
- [ ] Implements validation in oas-verify
- [ ] Adds PASS/FAIL test cases

## Test Results
```
Suite: 100% PASS (125/125)
Rule OAS31.XXX.YYY: PASS ✓
```

## Spec Reference
Link to OpenAPI spec section

## Checklist
- [ ] Rule catalog updated
- [ ] Tests added (PASS + FAIL)
- [ ] Implementation green
- [ ] Rationale docs written
```

---

## Code Style

- **Rust**: Follow `rustfmt` and `clippy` defaults
- **YAML**: 2-space indent
- **JSON**: 2-space indent (canonical output uses RFC 8785)
- **Markdown**: 80-char line wrap where practical

---

## Getting Help

- **Documentation**: See [SPEC.md](SPEC.md) and [RFC.md](RFC.md)
- **Issues**: Tag with `question` or `bug`
- **Discussions**: Use GitHub Discussions for design topics

---

## License

By contributing, you agree that your contributions will be licensed under the **Apache-2.0** license (see [LICENSE](LICENSE)).
