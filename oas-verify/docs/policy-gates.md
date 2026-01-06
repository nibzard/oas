# Policy Gates

Policy gates allow teams to enforce custom validation rules and policies without forking the oas-verify project. Use policy gates to:

- Enforce stricter rules for production APIs
- Allow experimental rules in development
- Block specific rules for legacy APIs
- Define team-specific validation policies

## Overview

Policy gates control validation behavior through:

1. **Rule filtering** - Allowlist/blocklist rules by pattern
2. **Severity tuning** - Override default severity levels
3. **Minimum severity** - Filter out issues below a threshold

## Policy File Format

Policies are defined in YAML or JSON files and loaded with the `--policy` flag.

### Example Policy (YAML)

```yaml
# Allow only structural and info rules
allow_rules:
  - "OAS31.STRUCT.**"
  - "OAS31.INFO.**"

# Block tag and link rules
block_rules:
  - "OAS31.TAG.*"
  - "OAS31.LINK.*"

# Report only errors and warnings (ignore info)
min_severity: warn

# Override specific rule severity
severity_overrides:
  "OAS31.STRUCT.MISSING_INFO": "ERROR"
```

### Example Policy (JSON)

```json
{
  "allow_rules": ["OAS31.STRUCT.**", "OAS31.INFO.**"],
  "block_rules": ["OAS31.TAG.*", "OAS31.LINK.*"],
  "min_severity": "warn",
  "severity_overrides": {
    "OAS31.STRUCT.MISSING_INFO": "ERROR"
  }
}
```

### Schema

A JSON Schema for policy files is available at `policy.schema.json` in the oas-verify directory.

| Field | Type | Description |
|-------|------|-------------|
| `allow_rules` | `string[]` | List of rule ID patterns to allow. If empty, all rules are allowed (unless blocked). |
| `block_rules` | `string[]` | List of rule ID patterns to block. Blocked rules are never executed. |
| `min_severity` | `string` | Minimum severity level to report: `"error"`, `"warn"`, or `"info"`. |
| `severity_overrides` | `object` | Map of rule IDs to severity levels: `"ERROR"`, `"WARN"`, or `"INFO"`. |

## Rule Patterns

Rule ID patterns use glob-style wildcards:

| Pattern | Matches | Examples |
|---------|---------|----------|
| `OAS31.STRUCT.MISSING_INFO` | Exact rule ID | `OAS31.STRUCT.MISSING_INFO` only |
| `OAS31.STRUCT.*` | Rules in category | `OAS31.STRUCT.MISSING_INFO`, `OAS31.STRUCT.MISSING_PATHS` |
| `OAS31.*.MISSING_INFO` | Rules across categories | `OAS31.STRUCT.MISSING_INFO`, `OAS31.INFO.MISSING_INFO` |
| `OAS31.**` | All OAS31 rules | Any rule starting with `OAS31.` |
| `**` | All rules | All rule IDs |

## CLI Flags

Policy behavior can be controlled via CLI flags. Flags override policy file settings.

### `--policy <file>`

Load a policy from a YAML or JSON file.

```bash
oas-verify verify openapi.yaml --policy team-policy.yaml
```

### `--allow-rule <pattern>`

Allow rules matching the pattern. Can be specified multiple times. If any `--allow-rule` flags are provided, only matching rules are executed (unless blocked).

```bash
# Allow only structural rules
oas-verify verify openapi.yaml --allow-rule "OAS31.STRUCT.**"

# Allow multiple categories
oas-verify verify openapi.yaml \
  --allow-rule "OAS31.STRUCT.**" \
  --allow-rule "OAS31.INFO.**"
```

### `--block-rule <pattern>`

Block rules matching the pattern. Can be specified multiple times. Blocked rules are never executed, even if they match an allow pattern.

```bash
# Block tag rules
oas-verify verify openapi.yaml --block-rule "OAS31.TAG.*"

# Block multiple categories
oas-verify verify openapi.yaml \
  --block-rule "OAS31.TAG.*" \
  --block-rule "OAS31.LINK.*"
```

### `--severity-level <error|warn|info>`

Set the minimum severity level to report. Issues below this level are filtered out.

```bash
# Report only errors
oas-verify verify openapi.yaml --severity-level error

# Report errors and warnings
oas-verify verify openapi.yaml --severity-level warn
```

### `--strict`

Treat warnings as errors. This is equivalent to `--severity-level error` but is applied after other policy settings.

```bash
oas-verify verify openapi.yaml --strict
```

## Common Use Cases

### Enforce Stricter Rules for Production

Create a `production-policy.yaml`:

```yaml
# Report only errors (no warnings or info)
min_severity: error

# Promote specific warnings to errors
severity_overrides:
  "OAS31.STRUCT.MISSING_INFO": "ERROR"
  "OAS31.OPERATION.RESPONSES_REQUIRED": "ERROR"
  "OAS31.PARAMETER.MISSING_NAME": "ERROR"
```

Use it:

```bash
oas-verify verify openapi.yaml --policy production-policy.yaml
```

### Allow Experimental Rules in Development

```bash
oas-verify verify openapi.yaml --allow-rule "OAS31.EXPERIMENTAL.**"
```

### Block Info-Level Rules

```bash
# Block all info-level rules (assuming they follow INFO.* pattern)
oas-verify verify openapi.yaml --block-rule "OAS31.INFO.*"
```

Or use severity level:

```bash
oas-verify verify openapi.yaml --severity-level warn
```

### Custom Rule Set for Different Teams

**Backend Team Policy** (`backend-policy.yaml`):

```yaml
allow_rules:
  - "OAS31.STRUCT.**"
  - "OAS31.OPERATION.**"
  - "OAS31.PARAMETER.**"
  - "OAS31.RESPONSE.**"
  - "OAS31.REQUESTBODY.**"

block_rules:
  - "OAS31.TAG.*"
  - "OAS31.INFO.*"
```

**Documentation Team Policy** (`docs-policy.yaml`):

```yaml
allow_rules:
  - "OAS31.STRUCT.**"
  - "OAS31.INFO.**"
  - "OAS31.TAG.**"
  - "OAS31.OPERATION.**"

block_rules:
  - "OAS31.SCHEMA.*"
  - "OAS31.COMPONENTS.*"
```

### CI/CD Integration

```bash
# In CI pipeline - fail on any errors
oas-verify verify openapi.yaml --severity-level error

# In pre-commit hook - fail on warnings
oas-verify verify openapi.yaml --strict

# In production deployment - use custom policy
oas-verify verify openapi.yaml --policy production-policy.yaml
```

## Precedence Order

When multiple policy sources are specified, they are applied in this order:

1. **Policy file** (`--policy`) - Base configuration
2. **CLI flags** (`--allow-rule`, `--block-rule`, `--severity-level`) - Override policy file
3. **Strict mode** (`--strict`) - Applied last, promotes WARN to ERROR

Example:

```bash
oas-verify verify openapi.yaml \
  --policy base-policy.yaml \
  --allow-rule "OAS31.STRUCT.**" \
  --block-rule "OAS31.TAG.*" \
  --severity-level warn \
  --strict
```

Precedence:
1. Load `base-policy.yaml`
2. Add `OAS31.STRUCT.**` to allow_rules
3. Add `OAS31.TAG.*` to block_rules
4. Set min_severity to `warn`
5. Set min_severity to `error` (from `--strict`)

## Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Validation passed (no ERROR-level issues) |
| 1 | Validation failed (ERROR-level issues found) |
| 2 | Configuration error (invalid policy file, invalid flags, file not found, etc.) |

## Examples

### List All Available Rules

```bash
# Use --allow-rule with a pattern that matches nothing
# to see which rules would be blocked
oas-verify verify openapi.yaml --allow-rule "NONE.**"
```

### Debug Policy Behavior

```bash
# Use --severity-level info to see all issues
oas-verify verify openapi.yaml --severity-level info --format json | jq '.'
```

### Combine with Other Flags

```bash
# Validate with policy, auto-detect version, output as JSON
oas-verify verify openapi.yaml \
  --policy team-policy.yaml \
  --oas-version auto \
  --format json
```

## See Also

- [JSON Schema](../policy.schema.json) - Policy file schema
- [Rules Reference](../RULES_REFERENCE.md) - Complete list of rule IDs
- [CLAUDE.md](../CLAUDE.md) - Project documentation
