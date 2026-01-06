# How to Add a Validation Rule

This guide explains the 5-step process for adding a new validation rule to oas-verify, backed by Torture Suite tests.

## Prerequisites

- Read [OpenAPI Specification](https://spec.openapis.org/oas/v3.1.0) section relevant to your rule
- Understand normative vs informational requirements
- Familiar with Rust (for implementation) and YAML (for test cases)

## 5-Step Process

### Step 1: Add Rule to Catalog

**File**: `oas-torture-suite/rules/oas31.rules.yaml`

Add a new rule entry:

```yaml
- id: OAS31.AREA.RULE_NAME
  oas_version: "3.1"
  level: must              # must/should/may/tool
  spec_ref: https://spec.openapis.org/oas/v3.1.0#section-name
  description: >
    Clear one-line description of what this rule validates.
    Cite the specific spec requirement (MUST/SHALL/SHOULD).
  status: active           # active/proposed/deprecated
  tests_pass: 0            # Will update after creating tests
  tests_fail: 0
```

**Rule ID Format**: `OAS{MAJOR}{MINOR}.{AREA}.{RULE_NAME}`
- Example: `OAS31.STRUCT.MISSING_INFO`
- Area categories: `STRUCT`, `INFO`, `PATHS`, `OPERATION`, `REF`, `SCHEMA`, `SEC`, etc.

**Level Guidelines**:
- `must`: Normative MUST/SHALL requirement from spec
- `should`: Normative SHOULD recommendation from spec
- `may`: Normative MAY option from spec
- `tool`: Tool-specific policy (e.g., remote ref blocking)

**Commit**: `Add rule catalog entry for OAS31.AREA.RULE_NAME`

---

### Step 2: Add Torture Suite Tests

**Directory**: `oas-torture-suite/cases/{category}/{rule-name}/`

Create **two** test case directories (PASS and FAIL):

#### PASS Case: `cases/{category}/valid-{scenario}/`

```bash
mkdir -p oas-torture-suite/cases/01-structure/valid-minimal-oas31
```

**Files**:

1. **openapi.yaml** - Valid spec that passes the rule
   ```yaml
   openapi: 3.1.0
   info:
     title: Valid API
     version: 1.0.0
   paths: {}
   ```

2. **expect.json** - Expected validation outcome
   ```json
   {
     "outcome": "PASS",
     "error_code": null,
     "message": null
   }
   ```

3. **rationale.md** - Explain why this passes
   ```markdown
   # Valid Minimal OAS 3.1 Document

   ## Scenario
   Minimal but complete OAS 3.1 document with all required fields.

   ## Expectation
   PASS - Document contains all required root fields per OAS 3.1 §4.8.1:
   - openapi: "3.1.0"
   - info object with title and version
   - paths object (may be empty)

   ## References
   - OAS 3.1 Specification §4.8.1: https://spec.openapis.org/oas/v3.1.0#openapi-object
   ```

4. **tags.json** - Categorization metadata
   ```json
   {
     "category": "structure",
     "area": "structure",
     "rules": ["OAS31.STRUCT.MISSING_OPENAPI"],
     "tags": ["openapi-object", "required-fields"]
   }
   ```

#### FAIL Case: `cases/{category}/{violation-name}/`

Follow same structure, but with:

1. **openapi.yaml** - Invalid spec violating the rule
2. **expect.json** - Expected failure
   ```json
   {
     "outcome": "FAIL",
     "error_code": "OAS31.STRUCT.MISSING_OPENAPI",
     "message": "Missing required root field: openapi"
   }
   ```
3. **rationale.md** - Explain why this fails
4. **tags.json** - Same rule ID as PASS case

**Verify Tests**:

```bash
# Lint test cases
cd oas-torture-suite
./cases/lint-cases.sh

# Run harness against oas-verify
cargo run --bin harness -- run --adapter oas-verify
```

**Commit**: `Add PASS/FAIL test cases for OAS31.AREA.RULE_NAME`

---

### Step 3: Implement Rule

**File**: `oas-verify/src/rules/mod.rs`

Add rule implementation:

```rust
pub struct YourRuleName;

impl Rule for YourRuleName {
    fn id(&self) -> &'static str {
        "OAS31.AREA.RULE_NAME"
    }

    fn validate(&self, spec: &Value) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();

        // Your validation logic here
        if let Some(obj) = spec.as_object() {
            if !obj.contains_key("required_field") {
                issues.push(ValidationIssue {
                    code: "OAS31.AREA.RULE_NAME".to_string(),
                    level: Severity::Error,
                    message: "Missing required field: required_field".to_string(),
                    json_pointer: "/".to_string(),
                });
            }
        }

        issues
    }
}
```

**Register Rule**: Add to `RuleRegistry::new_oas31()`:

```rust
pub fn new_oas31() -> Self {
    let mut registry = Self::new();
    // ... existing rules ...
    registry.register(Box::new(YourRuleName));
    registry
}
```

**Add Unit Tests**:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_your_rule_name_pass() {
        let spec = json!({
            "openapi": "3.1.0",
            "required_field": "value"
        });
        let rule = YourRuleName;
        let issues = rule.validate(&spec);
        assert!(issues.is_empty());
    }

    #[test]
    fn test_your_rule_name_fail() {
        let spec = json!({
            "openapi": "3.1.0"
        });
        let rule = YourRuleName;
        let issues = rule.validate(&spec);
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].code, "OAS31.AREA.RULE_NAME");
    }
}
```

**Run Tests**:

```bash
cd oas-verify
cargo test --lib your_rule_name
```

**Commit**: `Implement OAS31.AREA.RULE_NAME rule`

---

### Step 4: Verify Tests Pass (Green)

**Run Full Test Suite**:

```bash
# Build oas-verify
cd oas-verify
cargo build --release

# Run Torture Suite
cd ../oas-torture-suite
cargo run --bin harness -- run --adapter oas-verify

# Should see:
# ✅ PASS: cases/01-structure/valid-minimal-oas31
# ✅ FAIL: cases/01-structure/missing-openapi
```

**Verify Specific Cases**:

```bash
# Run single test case
cargo run --bin harness -- run \
  --case cases/01-structure/valid-minimal-oas31 \
  --adapter oas-verify

# Run all tests for a rule
cargo run --bin harness -- run \
  --rule OAS31.AREA.RULE_NAME \
  --adapter oas-verify
```

**Debug Failures**:

```bash
# Get detailed output
cargo run --bin harness -- run \
  --adapter oas-verify \
  --verbose

# Check expected vs actual in failures.json
cat reports/failures.json | jq '.'
```

**Commit**: `Fix test failures for OAS31.AREA.RULE_NAME`

---

### Step 5: Update Rule Catalog Stats

**File**: `oas-torture-suite/rules/oas31.rules.yaml`

Update test counts:

```yaml
- id: OAS31.AREA.RULE_NAME
  # ... other fields ...
  tests_pass: 1   # Number of PASS test cases
  tests_fail: 1   # Number of FAIL test cases
```

**Verify Linting**:

```bash
cd oas-torture-suite
./rules/lint-rules.sh
```

**Final Verification**:

```bash
# Run full suite
cargo run --bin harness -- run --adapter oas-verify

# Check summary
jq '.' reports/summary.json

# Should show your rule in both pass and fail counts
```

**Commit**: `Update rule catalog test counts for OAS31.AREA.RULE_NAME`

---

## Example: Complete Workflow

Let's walk through adding a real rule: `OAS31.STRUCT.MISSING_INFO`

### Step 1: Add to Catalog

```yaml
- id: OAS31.STRUCT.MISSING_INFO
  oas_version: "3.1"
  level: must
  spec_ref: https://spec.openapis.org/oas/v3.1.0#openapi-object
  description: "OpenAPI object MUST contain info field"
  status: active
  tests_pass: 0
  tests_fail: 0
```

### Step 2: Create Tests

**PASS**: `cases/01-structure/valid-minimal-oas31/openapi.yaml`
```yaml
openapi: 3.1.0
info:
  title: API
  version: 1.0.0
paths: {}
```

**FAIL**: `cases/01-structure/missing-root-info/openapi.yaml`
```yaml
openapi: 3.1.0
paths: {}  # Missing info field
```

### Step 3: Implement

```rust
pub struct MissingInfo;

impl Rule for MissingInfo {
    fn id(&self) -> &'static str {
        "OAS31.STRUCT.MISSING_INFO"
    }

    fn validate(&self, spec: &Value) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();
        if let Some(obj) = spec.as_object() {
            if !obj.contains_key("info") {
                issues.push(ValidationIssue {
                    code: "OAS31.STRUCT.MISSING_INFO".to_string(),
                    level: Severity::Error,
                    message: "Missing required root field: info".to_string(),
                    json_pointer: "/".to_string(),
                });
            }
        }
        issues
    }
}
```

### Step 4: Run Tests

```bash
cargo run --bin harness -- run --adapter oas-verify
# ✅ PASS: valid-minimal-oas31
# ✅ FAIL: missing-root-info
```

### Step 5: Update Stats

```yaml
tests_pass: 1
tests_fail: 1
```

---

## Common Pitfalls

### 1. Rule ID Mismatch
❌ **Wrong**: `OAS31_INFO_MISSING` vs `OAS31.INFO.MISSING`
✅ **Right**: Use `.` separator, format: `OAS{VER}.{AREA}.{NAME}`

### 2. Missing Test Files
❌ **Wrong**: Only openapi.yaml, missing expect.json or rationale.md
✅ **Right**: All 4 files required (openapi.yaml, expect.json, rationale.md, tags.json)

### 3. Incorrect JSON Pointer
❌ **Wrong**: `json_pointer: "#/info"` (extra `#`)
✅ **Right**: `json_pointer: "/info"`

### 4. Forgetting to Register Rule
❌ **Wrong**: Implemented rule but not in `RuleRegistry::new_oas31()`
✅ **Right**: `registry.register(Box::new(YourRuleName));`

### 5. Test Expectation Mismatch
❌ **Wrong**: PASS case expects error_code in expect.json
✅ **Right**: PASS → `outcome: "PASS"`, `error_code: null`

### 6. Normative Level Confusion
❌ **Wrong**: Using `level: should` for MUST requirement
✅ **Right**: Match spec language (MUST → `must`, SHOULD → `should`)

---

## Resources

- [Rule Catalog](../oas-torture-suite/rules/oas31.rules.yaml) - All active rules
- [Case Template](../oas-torture-suite/CASE_TEMPLATE/) - Test case skeleton
- [Test Cases](../oas-torture-suite/cases/) - Example implementations
- [Spec Reference](https://spec.openapis.org/oas/v3.1.0) - OpenAPI 3.1 spec

---

## Questions?

- Open an issue on GitHub
- Check existing rule implementations in `oas-verify/src/rules/mod.rs`
- Review test cases in `oas-torture-suite/cases/`

Happy rule authoring! 🚀
