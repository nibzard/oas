# OpenAPI Version Support Policy

## v0.1 Target: OAS 3.0 + 3.1 + 3.2

**Decision**: oas-torture-suite v0.1 and oas-verify v0.1 support **OpenAPI 3.0, 3.1, and 3.2**.

### Rationale

1. **Production Reality**: Most production APIs today use OAS 3.0; supporting all major versions maximizes utility
2. **Minimal Overhead**: OAS 3.0, 3.1, and 3.2 are structurally similar; only JSON Schema dialect and some new features differ
3. **Latest Features**: OAS 3.2 adds valuable new features (hierarchical tags, $self field, querystring parameters, etc.)
4. **Clear Migration Path**: Users can validate OAS 3.0/3.1 specs and migrate to 3.2 when ready

### Supported Specifications

| Version | Status | Notes |
|---------|--------|-------|
| OAS 3.2.0 | ✓ Supported (v0.1) | Full support (JSON Schema Draft 2020-12, hierarchical tags, $self field, etc.) |
| OAS 3.1.1 | ✓ Supported (v0.1) | Minor updates from 3.1.0 |
| OAS 3.1.0 | ✓ Supported (v0.1) | Full support (JSON Schema Draft 2020-12) |
| OAS 3.0.3 | ✓ Supported (v0.1) | Full support (JSON Schema Draft 05) |
| OAS 3.0.0-3.0.2 | ✓ Supported (v0.1) | Earlier 3.0.x versions |

### Key Differences: OAS 3.0 vs 3.1

| Feature | OAS 3.0 | OAS 3.1 |
|---------|---------|---------|
| **JSON Schema** | Draft 05 (subset) | Draft 2020-12 (full) |
| **nullable** | Separate property | `type: ["null", ...]` |
| **examples** | Plural keyword | Singular `example` |
| **webhooks** | Not supported | Native support |

**Important**: Structural validation rules are identical across OAS 3.0 and 3.1. The only difference is that OAS 3.0 excludes the `OAS31.SCHEMA.DIALECT_MISMATCH` rule (which is specific to JSON Schema Draft 2020-12).

### Rule ID Convention

All rule IDs use the `OAS31` prefix (structural rules are version-agnostic):

```
OAS31.STRUCT.MISSING_INFO
OAS31.REF.CYCLE_DETECTED
OAS31.SCHEMA.DIALECT_MISMATCH  # OAS 3.1 only
```

### Test Case Convention

Test cases exist for both OAS 3.0 and 3.1:

```yaml
# OAS 3.1 test case
openapi: 3.1.0
info:
  title: Test API
  version: 1.0.0
paths: {}

# OAS 3.0 test case
openapi: 3.0.3
info:
  title: Test API
  version: 1.0.0
paths: {}
```

### Version Detection

oas-verify will:
- Auto-detect OAS version from the `openapi` field
- Load appropriate rule registry (OAS 3.0 or 3.1)
- Validate with version-specific rules
- Support `--oas-version` flag to override auto-detection

Example:
```bash
# Auto-detect (default)
oas-verify verify openapi.yaml

# Explicit version
oas-verify verify openapi.yaml --oas-version 3.0
oas-verify verify openapi.yaml --oas-version 3.1
```

### Future Version Support

**Planned roadmap**:
- v0.2: Expand OAS 3.0 test coverage
- v0.3: Add OAS 3.2 support (separate rule catalog: `OAS32.*`)

Version support will be tracked in:
- `RULE_ID_FORMAT.md` (area prefixes per version)
- `TODO.md` (version-specific rule extraction tasks)
- Release notes (supported versions per release)

### References

- OpenAPI 3.1.0 Specification: https://spec.openapis.org/oas/v3.1.0
- OpenAPI 3.1.1 Specification: https://spec.openapis.org/oas/v3.1.1
- OpenAPI 3.0.3 Specification: https://spec.openapis.org/oas/v3.0.3
- Upgrading from 3.0 to 3.1: https://learn.openapis.org/upgrading/v3.0-to-v3.1.html
- [OpenAPI 3.1 Compared to 3.0.3](https://beeceptor.com/docs/concepts/openapi-what-is-new-3.1.0/)
- [OAS v3.1 and JSON Schema](https://apisyouwonthate.com/blog/openapi-v3-1-and-json-schema/)
