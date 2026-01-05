# OpenAPI Version Support Policy

## v0.1 Target: OAS 3.1 Only

**Decision**: oas-torture-suite v0.1 and oas-verify v0.1 will support **OpenAPI 3.1 only**.

### Rationale

1. **JSON Schema Alignment**: OAS 3.1 aligns with JSON Schema Draft 2020-12, providing a cleaner, more consistent foundation
2. **Clean Starting Point**: Focusing on one version enables 100% completion without version-specific complexity
3. **Future-Proof**: OAS 3.1 is the latest stable release, representing current best practices
4. **Clear Migration Path**: OAS 3.0 and 3.2 support will be added in later releases (v0.2+)

### Supported Specifications

| Version | Status | Notes |
|---------|--------|-------|
| OAS 3.1.0 | ✓ Supported (v0.1) | Initial target |
| OAS 3.1.1 | ✓ Supported (v0.1) | Minor updates from 3.1.0 |
| OAS 3.0.x | Planned | v0.2 or later |
| OAS 3.2 | Planned | After 3.0 support |

### Rule ID Convention

All rule IDs in v0.1 will use the `OAS31` prefix:

```
OAS31.STRUCT.MISSING_INFO
OAS31.REF.CYCLE_DETECTED
OAS31.SCHEMA.DIALECT_MISMATCH
```

### Test Case Convention

All test cases in v0.1 will target OAS 3.1:

```yaml
# openapi.yaml
openapi: 3.1.0
info:
  title: Test API
  version: 1.0.0
paths: {}
```

### Version Detection

oas-verify will:
- Detect OAS version from the `openapi` field
- Validate that the version is supported for the current release
- Fail with `OAS31.TOOL.UNSUPPORTED_VERSION` if version is not 3.1.x

### Future Version Support

**Planned roadmap**:
- v0.2: Add OAS 3.0 support (separate rule catalog: `OAS30.*`)
- v0.3: Add OAS 3.2 support (separate rule catalog: `OAS32.*`)

Version support will be tracked in:
- `RULE_ID_FORMAT.md` (area prefixes per version)
- `TODO.md` (version-specific rule extraction tasks)
- Release notes (supported versions per release)

### References

- OpenAPI 3.1.0 Specification: https://spec.openapis.org/oas/v3.1.0
- OpenAPI 3.1.1 Specification: https://spec.openapis.org/oas/v3.1.1
- Upgrading from 3.0 to 3.1: https://learn.openapis.org/upgrading/v3.0-to-v3.1.html
