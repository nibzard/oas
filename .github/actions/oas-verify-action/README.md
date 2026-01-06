# oas-verify-action

A GitHub Action that validates OpenAPI specifications using [oas-verify](https://github.com/your-org/oas).

## Usage

### Basic Example

```yaml
name: Validate OpenAPI Spec

on:
  pull_request:
    paths:
      - 'openapi.yaml'

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - uses: your-org/oas/.github/actions/oas-verify-action@v1
        with:
          spec-path: openapi.yaml
```

### Inputs

| Input | Required | Default | Description |
|-------|----------|---------|-------------|
| `spec-path` | No | `openapi.yaml` | Path to the OpenAPI specification file |
| `oas-version` | No | `auto` | OAS version to validate against (`auto`, `3.0`, `3.1`, `3.2`) |
| `format` | No | `text` | Output format (`text`, `json`, `suite-json`) |
| `strict` | No | `false` | Treat warnings as errors |
| `allow-remote-ref` | No | `''` | Allow remote `$ref` matching pattern (e.g., `https://example.com/**`) |
| `save-report` | No | `''` | Save validation report to this path (JSON format) |
| `save-fingerprint` | No | `''` | Save fingerprint to this path (JSON format) |
| `comment-on-pr` | No | `auto` | Comment on PR with results (`auto` to detect PR context, `false` to disable) |
| `max-issues-to-list` | No | `10` | Maximum number of issues to list in PR comment |
| `fail-on-error` | No | `true` | Fail the action if validation errors are found |

### Outputs

| Output | Description |
|--------|-------------|
| `summary` | Human-readable summary of validation results |
| `exit-code` | Validation exit code (0=pass, 1=errors, 2=config error) |
| `report-path` | Path to saved validation report (if `save-report` was specified) |
| `fingerprint-path` | Path to saved fingerprint (if `save-fingerprint` was specified) |

### Advanced Examples

#### Strict Mode

```yaml
- uses: your-org/oas/.github/actions/oas-verify-action@v1
  with:
    spec-path: api/openapi.yaml
    strict: true
```

#### JSON Output

```yaml
- uses: your-org/oas/.github/actions/oas-verify-action@v1
  with:
    spec-path: openapi.yaml
    format: json
```

#### Don't Fail on Errors (Report Only)

```yaml
- uses: your-org/oas/.github/actions/oas-verify-action@v1
  with:
    spec-path: openapi.yaml
    fail-on-error: false
```

#### Allow Remote References

```yaml
- uses: your-org/oas/.github/actions/oas-verify-action@v1
  with:
    spec-path: openapi.yaml
    allow-remote-ref: 'https://example.com/**'
```

#### Multiple Specs

```yaml
- uses: your-org/oas/.github/actions/oas-verify-action@v1
  with:
    spec-path: specs/v1/openapi.yaml
    oas-version: 3.0

- uses: your-org/oas/.github/actions/oas-verify-action@v1
  with:
    spec-path: specs/v2/openapi.yaml
    oas-version: 3.1
```

#### Using Outputs

```yaml
jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - id: validate
        uses: your-org/oas/.github/actions/oas-verify-action@v1
        with:
          spec-path: openapi.yaml
          save-report: validation-report.json

      - name: Check result
        run: |
          echo "Summary: ${{ steps.validate.outputs.summary }}"
          echo "Exit code: ${{ steps.validate.outputs.exit-code }}"

      - name: Upload report
        if: always()
        uses: actions/upload-artifact@v4
        with:
          name: validation-report
          path: ${{ steps.validate.outputs.report-path }}
```

#### Save Fingerprint for Diff Detection

```yaml
- uses: your-org/oas/.github/actions/oas-verify-action@v1
  id: validate
  with:
    spec-path: openapi.yaml
    save-fingerprint: fingerprint.json

- name: Detect spec changes
  run: |
    if [ -f "previous-fingerprint.json" ]; then
      if diff -q previous-fingerprint.json ${{ steps.validate.outputs.fingerprint-path }}; then
        echo "No changes detected in spec structure"
      else
        echo "Spec structure has changed!"
        exit 1
      fi
    fi
```

## Exit Codes

- `0`: Validation passed (no ERROR-level issues)
- `1`: Validation failed (ERROR-level issues found)
- `2`: Configuration error (file not found, invalid OAS version, etc.)

## PR Commenting

When running in a pull request context, the action automatically posts a validation summary as a comment on the PR. This provides immediate feedback to reviewers and contributors about the spec's validity.

### Comment Behavior

- **Automatic detection**: With `comment-on-pr: auto` (default), the action detects if it's running in a PR context and automatically comments
- **Manual control**: Set `comment-on-pr: false` to disable PR commenting
- **Top issues**: Shows up to `max-issues-to-list` issues (default: 10) with their locations and error codes
- **Pass/fail status**: Clearly displays whether validation passed or failed
- **Editable**: Comments can be updated if the action runs multiple times (same workflow)

### Disabling PR Comments

If you don't want PR comments (e.g., for internal tools or CI-only validation):

```yaml
- uses: your-org/oas/.github/actions/oas-verify-action@v1
  with:
    spec-path: openapi.yaml
    comment-on-pr: false
```

### Controlling Issue List Size

To show more or fewer issues in the PR comment:

```yaml
- uses: your-org/oas/.github/actions/oas-verify-action@v1
  with:
    spec-path: openapi.yaml
    max-issues-to-list: 20  # Show up to 20 issues instead of default 10
```

### Example PR Comment

```markdown
## OpenAPI Validation Results

**Status**: ❌ FAILED

**Summary**: 3 errors found

### Top Issues

1. **OAS31.STRUCT.MISSING_INFO** - ERROR
   - Location: `#/info`
   - Missing required root field: info

2. **OAS31.PATHS.INVALID_TYPE** - ERROR
   - Location: `#/paths`
   - paths must be an object, but found: string

3. **OAS31.REF.LOCAL_NOT_FOUND** - ERROR
   - Location: `#/components/schemas/User`
   - Local $ref could not be resolved: #/components/schemas/Person

---
Validated with oas-verify v0.1.0
```

## License

Apache-2.0
