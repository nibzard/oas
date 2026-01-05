# Info Object Requirements Extraction

Extracted from OpenAPI 3.1 Specification Section 4.8.2
Spec URL: https://spec.openapis.org/oas/v3.1.0.html#info-object

## Extracted Requirements

### 1. **title** field (MUST/REQUIRED)
- **Requirement**: The `title` field is REQUIRED and MUST be a string containing the title of the API
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#info-object
- **Validation**: Check that field exists and is a non-empty string
- **Proposed Rule ID**: `OAS31.INFO.MISSING_TITLE`

### 2. **version** field (MUST/REQUIRED)
- **Requirement**: The `version` field is REQUIRED and MUST be a string containing the version of the OpenAPI document (distinct from OpenAPI Specification version or API implementation version)
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#info-object
- **Validation**: Check that field exists and is a non-empty string
- **Proposed Rule ID**: `OAS31.INFO.MISSING_VERSION`

### 3. **termsOfService** field (CONDITIONAL MUST)
- **Requirement**: If present, the `termsOfService` field MUST be in the form of a URL
- **Level**: MUST (when present)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#info-object
- **Validation**: Validate URL format if field is present
- **Proposed Rule ID**: `OAS31.INFO.INVALID_TERMS_OF_SERVICE`

### 4. **description** field (MAY)
- **Requirement**: The `description` field MAY contain CommonMark syntax for rich text representation
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#info-object
- **Validation**: Informational - if present, should validate CommonMark syntax
- **Note**: Not normative, tooling MAY support CommonMark rendering

### 5. **contact** object (MAY)
- **Requirement**: The `contact` field MAY contain a Contact Object with contact information for the exposed API
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#info-object
- **Validation**: If present, must be a valid Contact Object
- **Note**: Contact Object has its own validation rules (see Section 4.8.3)

### 6. **license** object (MAY)
- **Requirement**: The `license` field MAY contain a License Object with license information for the exposed API
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#info-object
- **Validation**: If present, must be a valid License Object
- **Note**: License Object has its own validation rules (see Section 4.8.4)

### 7. Specification Extensions (MAY)
- **Requirement**: This object MAY be extended with Specification Extensions
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#info-object
- **Validation**: Extensions must follow `x-` prefix pattern (defined in Section 4.9)

## Summary Table

| Rule | Level | Testable | Status |
|------|-------|----------|--------|
| title field required | MUST | Yes | New rule needed |
| version field required | MUST | Yes | New rule needed |
| termsOfService URL format | MUST | Yes | New rule needed |
| description CommonMark | MAY | No | Informational |
| contact object | MAY | Yes | Delegated to Contact Object rules |
| license object | MAY | Yes | Delegated to License Object rules |

## Notes for Implementation

1. **title validation**: Should be a non-empty string. The spec doesn't define specific format requirements beyond being a string.

2. **version validation**: Should be a non-empty string. The spec explicitly states this is the OpenAPI document version, NOT the OAS version (from `openapi` field) or API implementation version.

3. **termsOfService validation**: Should validate as a URL (RFC 3986). The spec says "MUST be in the form of a URL".

4. **Contact/License objects**: These have their own validation requirements in Sections 4.8.3 and 4.8.4. Should validate those separately.

## Proposed New Rules

```yaml
- id: OAS31.INFO.MISSING_TITLE
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#info-object"
  description: "Info object must contain a title field"
  status: proposed

- id: OAS31.INFO.MISSING_VERSION
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#info-object"
  description: "Info object must contain a version field"
  status: proposed

- id: OAS31.INFO.INVALID_TERMS_OF_SERVICE
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#info-object"
  description: "If termsOfService field is present, it must be a valid URL"
  status: proposed
```

## Test Cases Needed

### PASS cases:
- Info object with only required fields (title, version)
- Info object with all optional fields present and valid
- Info object with termsOfService as valid URL

### FAIL cases:
- Info object missing title field
- Info object missing version field
- Info object with title as empty string
- Info object with version as empty string
- Info object with invalid termsOfService URL (e.g., "not-a-url")
- Info object with termsOfService as non-string value

## Related Sections

- **Contact Object** (Section 4.8.3): Defines validation for contact information
- **License Object** (Section 4.8.4): Defines validation for license information
- **Specification Extensions** (Section 4.9): Defines `x-` prefix pattern for extensions
