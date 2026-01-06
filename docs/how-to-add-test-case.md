# How to Add a Test Case

This guide explains how to add test cases to the Torture Suite to validate OpenAPI spec compliance.

## Prerequisites

- Understand the rule you're testing (read [OpenAPI spec](https://spec.openapis.org/oas/v3.1.0))
- Know whether the scenario should PASS or FAIL
- Familiar with YAML and JSON

## Test Case Structure

Each test case is a directory with 4 required files:

```
cases/{category}/{test-case-name}/
├── openapi.yaml      # OpenAPI spec to validate
├── expect.json       # Expected validation outcome
├── rationale.md      # Explanation of scenario
└── tags.json         # Categorization metadata
```

### File Requirements

All 4 files are **required**. Missing files will fail CI lint checks.

---

## Step-by-Step Guide

### Step 1: Choose Category

Place test case in appropriate category directory:

```
cases/
├── 01-structure/      # Root object, required fields
├── 02-paths/          # Paths object, path items
├── 03-operations/     # Operation object, HTTP methods
├── 04-responses/      # Response object, status codes
├── 05-parameters/     # Parameter object, in/body
├── 06-request-body/   # RequestBody object
├── 07-media-type/     # MediaType object, content
├── 08-components/     # Components object
├── 09-security-schemes/ # Security Scheme object
├── 10-info/           # Info object
├── 11-refs/           # $ref resolution
└── 03-schema/         # Schema Object, JSON Schema
```

**Example**: For a missing info.title test, use `cases/10-info/`

---

### Step 2: Create Directory

```bash
cd oas-torture-suite/cases/10-info
mkdir info-missing-title
cd info-missing-title
```

**Naming Conventions**:
- PASS cases: `valid-*` or `*-valid-*`
- FAIL cases: `{rule-name}` or `{violation-name}`
- Use kebab-case (lowercase, hyphens)

Examples:
- ✅ `valid-minimal-oas31`
- ✅ `info-missing-title`
- ✅ `ref-with-sibling-fields`
- ❌ `test_case_01` (snake_case)
- ❌ `MissingTitle` (PascalCase)

---

### Step 3: Create openapi.yaml

This is the spec being validated.

#### For PASS Cases

```yaml
openapi: 3.1.0
info:
  title: Sample API
  version: 1.0.0
paths:
  /users:
    get:
      responses:
        '200':
          description: Success
```

**Requirements**:
- Must be valid YAML (or JSON)
- Should be minimal but realistic
- Must exercise the rule being tested
- Can include other valid patterns

#### For FAIL Cases

```yaml
openapi: 3.1.0
info:
  # Missing required title field
  version: 1.0.0
paths: {}
```

**Requirements**:
- Must violate exactly one rule (or specific set)
- Should be minimal - only the violation
- Don't add extra violations unless testing multiple rules
- Violation should be obvious

**Tips**:
- Use comments (`#`) to explain what's missing
- Keep specs small (5-20 lines typical)
- Focus on the specific violation

---

### Step 4: Create expect.json

Expected validation result.

#### For PASS Cases

```json
{
  "outcome": "PASS",
  "error_code": null,
  "message": null
}
```

#### For FAIL Cases

```json
{
  "outcome": "FAIL",
  "error_code": "OAS31.INFO.MISSING_TITLE",
  "message": "Info object missing required field: title"
}
```

**Field Definitions**:

| Field | Type | PASS | FAIL |
|-------|------|------|------|
| `outcome` | string | `"PASS"` | `"FAIL"` |
| `error_code` | string or null | `null` | Rule ID (e.g., `"OAS31.INFO.MISSING_TITLE"`) |
| `message` | string or null | `null` | Human-readable error message |

**Message Guidelines**:
- Match what oas-verify outputs
- Be specific: "Missing required field: title"
- Include location hints: "Info object missing required field: title"
- Test actual output: `oas-verify verify openapi.yaml`

---

### Step 5: Create rationale.md

Explain **why** this test case exists.

```markdown
# Info Object Missing Title

## Scenario
OpenAPI document with info object that is missing the required title field.

## Expectation
**FAIL** with error code `OAS31.INFO.MISSING_TITLE`

Per OAS 3.1 §4.8.2 (Info Object), the info field is required, and within it:
> title: string. REQUIRED. The title of the API.

## Specification Reference
- OpenAPI 3.1 Specification §4.8.2: https://spec.openapis.org/oas/v3.1.0#info-object
- Rule: OAS31.INFO.MISSING_TITLE

## Related Test Cases
- PASS: `../valid-minimal-oas31/` - Info with all required fields
- FAIL: `../info-missing-version/` - Missing version instead
```

**Required Sections**:
- **Scenario**: What this test validates
- **Expectation**: PASS/FAIL with rule ID
- **Specification Reference**: Link to spec section

**Optional Sections**:
- **Related Test Cases**: Cross-reference similar tests
- **Notes**: Edge cases, ambiguity, discussion

**Tips**:
- Quote spec text directly (use `>` blockquote)
- Include exact spec section number
- Link to spec URL
- Explain normative requirement (MUST/SHALL/SHOULD)

---

### Step 6: Create tags.json

Categorization metadata for filtering and reporting.

```json
{
  "category": "info",
  "area": "structure",
  "rules": [
    "OAS31.INFO.MISSING_TITLE"
  ],
  "tags": [
    "info-object",
    "required-fields",
    "title"
  ]
}
```

**Field Definitions**:

| Field | Type | Description |
|-------|------|-------------|
| `category` | string | Directory name (e.g., `"info"`, `"refs"`) |
| `area` | string | High-level area (e.g., `"structure"`, `"operations"`) |
| `rules` | array | Rule IDs this case validates |
| `tags` | array | Free-form tags for filtering |

**Tags Guidelines**:
- Use kebab-case
- Include object type: `"info-object"`, `"parameter-object"`
- Include concern: `"required-fields"`, `"validation"`, `"uniqueness"`
- Include specific keywords: `"$ref"`, `"title"`, `"cycle"`

**Examples**:
```json
{
  "category": "refs",
  "area": "refs",
  "rules": ["OAS31.REF.CYCLE_DETECTED"],
  "tags": ["ref", "cycle", "circular-reference"]
}
```

---

### Step 7: Validate Test Case

Run the linter to check all files are present:

```bash
cd oas-torture-suite
./cases/lint-cases.sh
```

Expected output:
```
✅ info-missing-title: All required files present
```

If you see errors:
```
❌ info-missing-title: Missing rationale.md
```
Create the missing file.

---

### Step 8: Run Test Against Harness

```bash
# Build harness
cd oas-torture-suite/harness
cargo build --release

# Run single test case
./target/release/harness run \
  --case ../cases/10-info/info-missing-title \
  --adapter oas-verify
```

Expected output:
```
Running test case: info-missing-title
✅ Expected: FAIL (OAS31.INFO.MISSING_TITLE)
✅ Observed: FAIL (OAS31.INFO.MISSING_TITLE)
✅ Test passed
```

If the test fails:
```
❌ Expected: FAIL (OAS31.INFO.MISSING_TITLE)
❌ Observed: PASS
❌ Test failed
```

**Debug**:
1. Check `openapi.yaml` - is the violation actually present?
2. Check `expect.json` - is the error_code correct?
3. Run oas-verify directly: `oas-verify verify openapi.yaml`
4. Compare output with expected message

---

### Step 9: Run Full Suite (Optional)

```bash
# Run all tests
cargo run --bin harness -- run --adapter oas-verify

# Run specific category
cargo run --bin harness -- run \
  --category info \
  --adapter oas-verify

# Run specific rule
cargo run --bin harness -- run \
  --rule OAS31.INFO.MISSING_TITLE \
  --adapter oas-verify
```

Check results:
```bash
# Summary
cat reports/summary.json | jq '.'

# Failures
cat reports/failures.json | jq '.'
```

---

## Complete Example

Let's create a complete test case from scratch.

### Scenario: Test that operation requires responses field

**Step 1**: Create directory
```bash
cd oas-torture-suite/cases/03-operations
mkdir operation-no-responses
cd operation-no-responses
```

**Step 2**: Create `openapi.yaml`
```yaml
openapi: 3.1.0
info:
  title: Test API
  version: 1.0.0
paths:
  /users:
    get:
      # Missing responses field
      operationId: getUsers
```

**Step 3**: Create `expect.json`
```json
{
  "outcome": "FAIL",
  "error_code": "OAS31.OPERATION.RESPONSES_REQUIRED",
  "message": "Operation object missing required field: responses"
}
```

**Step 4**: Create `rationale.md`
```markdown
# Operation Missing Responses

## Scenario
Operation object without the required responses field.

## Expectation
**FAIL** with `OAS31.OPERATION.RESPONSES_REQUIRED`

Per OAS 3.1 §4.8.9 (Operation Object):
> responses: Responses Object. REQUIRED. The list of possible responses as they are returned from executing this operation.

## Specification Reference
- OpenAPI 3.1 Specification §4.8.9: https://spec.openapis.org/oas/v3.1.0#operation-object

## Related Test Cases
- PASS: `../operation-with-responses/` - Valid operation with responses
```

**Step 5**: Create `tags.json`
```json
{
  "category": "operations",
  "area": "operations",
  "rules": ["OAS31.OPERATION.RESPONSES_REQUIRED"],
  "tags": ["operation-object", "required-fields", "responses"]
}
```

**Step 6**: Validate
```bash
cd oas-torture-suite
./cases/lint-cases.sh
```

**Step 7**: Run test
```bash
cargo run --bin harness -- run \
  --case cases/03-operations/operation-no-responses \
  --adapter oas-verify
```

✅ Test passes!

---

## Common Pitfalls

### 1. Missing Files
❌ **Wrong**: Only `openapi.yaml` and `expect.json`
✅ **Right**: All 4 files required (add `rationale.md` and `tags.json`)

**Fix**: Run `./cases/lint-cases.sh` to catch missing files

### 2. Wrong outcome in expect.json
❌ **Wrong**: PASS case has `"outcome": "FAIL"`
✅ **Right**: PASS → `"PASS"`, FAIL → `"FAIL"`

### 3. Mismatched error_code
❌ **Wrong**: `"error_code": "OAS31.INFO.MISSING_TITLE"` but validator returns `"OAS31.INFO.TITLE_NON_EMPTY"`
✅ **Right**: Run `oas-verify verify openapi.yaml` to get actual error code

### 4. Empty or vague rationale.md
❌ **Wrong**:
```markdown
# Test

Missing title field.
```
✅ **Right**:
```markdown
# Info Object Missing Title

## Scenario
OpenAPI document with info object that is missing the required title field.

## Expectation
**FAIL** with `OAS31.INFO.MISSING_TITLE`
Per OAS 3.1 §4.8.2: title is REQUIRED.
```

### 5. Testing multiple violations in one case
❌ **Wrong**: Missing both title AND version in one test
✅ **Right**: One violation per test case (unless testing interaction)

**Exception**: Testing rule priority or specific violation combinations

### 6. Invalid YAML syntax
❌ **Wrong**:
```yaml
info:
title: API  # Wrong indentation
```
✅ **Right**: Validate with YAML linter or online validator

### 7. Forgetting to add new rules to catalog
❌ **Wrong**: Test references `OAS31.NEW_RULE` but rule not in catalog
✅ **Right**: Add rule to `rules/oas31.rules.yaml` first

---

## Testing Checklist

Before committing, verify:

- [ ] All 4 files present (openapi.yaml, expect.json, rationale.md, tags.json)
- [ ] `openapi.yaml` is valid YAML
- [ ] `expect.json` has correct outcome (PASS/FAIL)
- [ ] `expect.json` error_code matches actual validator output
- [ ] `rationale.md` explains scenario and references spec
- [ ] `tags.json` includes correct rule ID and category
- [ ] Test passes with harness: `harness run --case <path>`
- [ ] Directory name follows naming convention
- [ ] Test case is in correct category directory

---

## CI/CD Integration

All test cases are validated in CI:

1. **Lint check** (`.github/workflows/lint-test-cases.yml`)
   - Runs `cases/lint-cases.sh`
   - Fails if files missing or invalid

2. **Harness check** (`.github/workflows/test-harness.yml`)
   - Runs full Torture Suite
   - Fails if any test mismatches
   - Uploads `summary.json` and `failures.json`

---

## Resources

- [Case Template](../oas-torture-suite/CASE_TEMPLATE/) - Copy-paste template
- [Existing Test Cases](../oas-torture-suite/cases/) - Examples
- [Rule Catalog](../oas-torture-suite/rules/oas31.rules.yaml) - All rules
- [Harness Docs](../oas-torture-suite/harness/README.md) - Test runner guide

---

## Questions?

- Check existing test cases for examples
- Read [OpenAPI spec](https://spec.openapis.org/oas/v3.1.0) for requirements
- Review harness output for debug info
- Open GitHub issue for help

Happy test case authoring! ✅
