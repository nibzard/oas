# Rule ID Format Specification

## Format

```
OAS{MAJOR}{MINOR}.{AREA}.{RULE_NAME}
```

## Components

| Component | Description | Examples |
|-----------|-------------|----------|
| `OAS` | Fixed prefix for OpenAPI Specification rules | `OAS` |
| `{MAJOR}{MINOR}` | OAS version (no separator) | `31`, `30`, `32` |
| `{AREA}` | Functional area (see below) | `STRUCT`, `REF`, `SCHEMA` |
| `{RULE_NAME}` | SCREAMING_SNAKE_CASE descriptive name | `MISSING_INFO`, `CYCLE_DETECTED` |

## Valid Areas

| Area | Description |
|------|-------------|
| `STRUCT` | Document structure, required fields, object types |
| `REF` | `$ref` resolution, Reference Object rules |
| `SCHEMA` | Schema Object, JSON Schema dialect |
| `PARAM` | Parameter Object rules |
| `RESP` | Response Object rules |
| `REQBODY` | RequestBody Object rules |
| `SEC` | Security Scheme, Security Requirement |
| `COMP` | Components Object rules |
| `OP` | Operation Object rules |
| `PATH` | Paths/Path Item Object rules |
| `INFO` | Info Object rules |
| `SERVER` | Server Object rules |
| `TOOL` | Tool-specific policies (not from spec) |

## Examples

```
OAS31.STRUCT.MISSING_INFO
OAS31.REF.CYCLE_DETECTED
OAS31.SCHEMA.DIALECT_MISMATCH
OAS31.PARAM.MISSING_NAME
OAS31.TOOL.REMOTE_REF_BLOCKED
OAS30.PATH.INVALID_PATTERN
```

## Stability

Rule IDs are **stable identifiers**. Once published:
- NEVER reuse a Rule ID for a different rule
- NEVER change the ID of an existing rule
- Deprecate rules by adding `_DEPRECATED` suffix, do not delete

## Cross-Repo Usage

Both `oas-torture-suite` and `oas-verify` MUST use identical Rule IDs:
- **Torture Suite**: Rule catalog entries reference rules by ID
- **oas-verify**: Rule implementations emit errors with matching IDs
- **Harness**: Maps expect.json entries to validator outputs via Rule ID

## Versioning

- `{MAJOR}{MINOR}` prefix denotes OAS version, not tool version
- OAS 3.1 rules → `OAS31.*`
- OAS 3.0 rules → `OAS30.*`
- When a rule applies across versions, create separate IDs (e.g., `OAS30.STRUCT.MISSING_INFO`, `OAS31.STRUCT.MISSING_INFO`)
