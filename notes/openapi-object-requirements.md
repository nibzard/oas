# OpenAPI Object Requirements Extraction

Extracted from OpenAPI 3.1 Specification Section 4.8.1
Spec URL: https://spec.openapis.org/oas/v3.1.0.html#openapi-object

## Extracted Requirements

### 1. **openapi** field (MUST/REQUIRED)
- **Requirement**: The `openapi` field is REQUIRED and MUST be a string containing the version number of the OpenAPI Specification
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#openapi-object
- **Validation**: Check that field exists, is a string, and contains valid OAS version (e.g., "3.1.0")
- **Already in catalog**: `OAS31.STRUCT.MISSING_OPENAPI` ✓

### 2. **info** field (MUST/REQUIRED)
- **Requirement**: The `info` field is REQUIRED and must be an Info Object
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#openapi-object
- **Validation**: Check that field exists and contains valid Info Object
- **Already in catalog**: `OAS31.STRUCT.MISSING_INFO` ✓

### 3. **jsonSchemaDialect** field (CONDITIONAL MUST)
- **Requirement**: If present, the `jsonSchemaDialect` field MUST be in the form of a URI
- **Level**: MUST (when present)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#openapi-object
- **Validation**: Validate URI format if field is present
- **Proposed Rule ID**: `OAS31.OPENAPI.INVALID_JSON_SCHEMA_DIALECT`

### 4. **paths** OR **components** OR **webhooks** (MUST)
- **Requirement**: Document MUST contain at least `paths`, `components`, or `webhooks` field
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#oasDocument (section 3.1)
- **Validation**: Check that at least one of these fields exists
- **Already in catalog**: `OAS31.STRUCT.MISSING_PATHS` (but needs expansion to include components/webhooks)

### 5. **tags** array uniqueness (MUST)
- **Requirement**: Each tag name in the `tags` array MUST be unique
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#openapi-object
- **Validation**: Check for duplicate tag names in the array
- **Proposed Rule ID**: `OAS31.OPENAPI.DUPLICATE_TAGS`

### 6. **servers** default behavior (MAY/SHOULD)
- **Requirement**: If `servers` property is not provided or is an empty array, default value is Server Object with url value of `/`
- **Level**: SHOULD (behavioral)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#openapi-object
- **Validation**: Informational - tooling should handle this gracefully
- **Proposed Rule ID**: `OAS31.OPENAPI.MISSING_SERVERS_DEFAULT` (informational)

### 7. Specification Extensions (MAY)
- **Requirement**: This object MAY be extended with Specification Extensions
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#openapi-object
- **Validation**: Extensions must follow `x-` prefix pattern (defined in 4.9)

## Summary Table

| Rule | Level | Testable | Status |
|------|-------|----------|--------|
| openapi field required | MUST | Yes | ✓ In catalog |
| info field required | MUST | Yes | ✓ In catalog |
| jsonSchemaDialect URI format | MUST | Yes | New rule needed |
| paths/components/webhooks required | MUST | Yes | Partially in catalog |
| tags array uniqueness | MUST | Yes | New rule needed |
| servers default behavior | SHOULD | No | Informational |

## Notes for Implementation

1. **jsonSchemaDialect validation**: Need to validate URI format. Should check if it's a valid RFC 3986 URI.

2. **Tags uniqueness**: Straightforward array deduplication check. Case-sensitive comparison.

3. **paths/components/webhooks**: Current rule only checks for `paths`. Need to expand to accept any of the three fields as valid.

4. **Default servers**: This is behavioral guidance, not a validation rule. Tools should insert default server object when processing, but this doesn't need a failing test case.

## Proposed New Rules

```yaml
- id: OAS31.OPENAPI.INVALID_JSON_SCHEMA_DIALECT
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#openapi-object"
  description: "If jsonSchemaDialect field is present, it must be a valid URI"
  status: proposed

- id: OAS31.OPENAPI.DUPLICATE_TAGS
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#openapi-object"
  description: "Tag names in the tags array must be unique"
  status: proposed
```
