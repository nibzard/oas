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
| `fail-on-error` | No | `true` | Fail the action if validation errors are found |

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

## Exit Codes

- `0`: Validation passed (no ERROR-level issues)
- `1`: Validation failed (ERROR-level issues found)
- `2`: Configuration error (file not found, invalid OAS version, etc.)

## License

Apache-2.0
