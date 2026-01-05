# Operation Object Requirements Extraction

Extracted from OpenAPI 3.1 Specification Section 4.8.10
Spec URL: https://spec.openapis.org/oas/v3.1.0.html#operation-object

## Extracted Requirements

### 1. **operationId** uniqueness (MUST)
- **Requirement**: The `operationId` MUST be unique among all operations described in the API
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: Check for duplicate operationId values across all operations in the document
- **Proposed Rule ID**: `OAS31.OPERATION.DUPLICATE_OPERATION_ID`

### 2. **responses** field (MUST/REQUIRED)
- **Requirement**: The `responses` field is required and MUST contain at least one response
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: Check that responses field exists and contains at least one response code
- **Proposed Rule ID**: `OAS31.OPERATION.MISSING_RESPONSES`

### 3. **parameters** list MUST NOT contain duplicates (MUST)
- **Requirement**: The parameters list of an Operation Object MUST NOT include duplicated parameters. A unique parameter is defined by a combination of a name and location
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: Check for duplicate (name, location) pairs in the operation's parameters array
- **Note**: This combines with Path Item parameters; duplicates across both levels are also invalid
- **Proposed Rule ID**: `OAS31.OPERATION.DUPLICATE_PARAMETERS`

### 4. **requestBody** with GET/HEAD/DELETE (SHOULD NOT)
- **Requirement**: A request body is not expected for certain HTTP methods (GET, HEAD, DELETE). The `requestBody` field SHOULD NOT be used with these methods
- **Level**: SHOULD NOT
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: Warn if requestBody is present with GET, HEAD, or DELETE methods
- **Note**: While technically possible per RFC 7231, it's discouraged due to unclear semantics
- **Proposed Rule ID**: `OAS31.OPERATION.REQUEST_BODY_WITH_GET_METHOD`

### 5. **deprecated** field behavior (SHOULD)
- **Requirement**: If the `deprecated` property is set to `true`, consumers SHOULD refrain from usage of the operation
- **Level**: SHOULD (advisory)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: Informational - no validation needed, just metadata
- **Note**: This is a warning to API consumers, not a validation error

### 6. **operationId** naming convention (RECOMMENDED)
- **Requirement**: The `operationId` is RECOMMENDED to follow common programming naming conventions
- **Level**: RECOMMENDED (advisory)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: Style recommendation - not enforced
- **Note**: Suggests following conventions like camelCase or snake_case

### 7. **tags** field (MAY)
- **Requirement**: The `tags` field MAY be used to group operations into logical categories
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: If present, tags must reference top-level tags defined in the OpenAPI object
- **Note**: Used for organizing operations in documentation

### 8. **summary** and **description** fields (MAY)
- **Requirement**: The `summary` and `description` fields MAY contain CommonMark syntax
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: Informational - CommonMark rendering is optional
- **Note**: summary is short; description can be longer with CommonMark

### 9. **externalDocs** field (MAY)
- **Requirement**: The `externalDocs` field MAY contain additional external documentation
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: If present, must be a valid External Documentation Object
- **Note**: Overrides top-level externalDocs for this operation

### 10. **security** overrides (MAY)
- **Requirement**: The `security` field MAY override the Security Requirement defined at the OpenAPI object level. An empty array `[]` can remove security
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: If present, must be an array of valid Security Requirement Objects
- **Note**: Empty array removes all security requirements for this operation

### 11. **servers** overrides (MAY)
- **Requirement**: The `servers` field MAY override the Server Object defined at the Path Item or OpenAPI object level
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: If present, must be an array of valid Server Objects
- **Note**: Overrides all other server definitions for this operation

### 12. **callbacks** field (MAY)
- **Requirement**: The `callbacks` field MAY define out-of-band callbacks
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: If present, must be a map of Callback Objects
- **Note**: Callbacks are out-of-band requests initiated by the API provider

### 13. Specification Extensions (MAY)
- **Requirement**: This object MAY be extended with Specification Extensions
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#operation-object
- **Validation**: Extensions must follow `x-` prefix pattern (defined in Section 4.9)

## Summary Table

| Rule | Level | Testable | Status |
|------|-------|----------|--------|
| operationId uniqueness | MUST | Yes | New rule needed |
| responses field required | MUST | Yes | New rule needed |
| parameters uniqueness | MUST | Yes | New rule needed |
| requestBody with GET/HEAD/DELETE | SHOULD NOT | Yes | New rule needed |
| deprecated usage warning | SHOULD | No | Advisory |
| operationId naming convention | RECOMMENDED | No | Style guide |
| tags reference top-level tags | MAY | Yes | New rule needed |
| summary/description CommonMark | MAY | No | Informational |
| externalDocs validation | MAY | Yes | Delegated to External Docs Object |
| security overrides | MAY | Yes | Delegated to Security Requirement Object |
| servers overrides | MAY | Yes | Delegated to Server Object |
| callbacks validation | MAY | Yes | Delegated to Callback Object |

## Notes for Implementation

### Parameter Uniqueness Across Levels
- Parameters can be defined at Path Item level and Operation level
- Operation parameters can override Path Item parameters
- Uniqueness check must consider both levels combined
- A parameter is unique by `(name, location)` combination
- Location values: `query`, `header`, `path`, `cookie`

### Operation ID Uniqueness
- Must be unique across ALL operations in the entire API document
- Includes operations in different paths, different HTTP methods
- Case-sensitive comparison
- Common pattern: `resource.action` or `resourceAction`

### Request Body Validation
- GET, HEAD, DELETE methods SHOULD NOT have requestBody
- This is a SHOULD NOT, not MUST NOT - so warn rather than fail
- Some APIs use this technically (though discouraged)
- POST, PUT, PATCH, OPTIONS, TRACE commonly have requestBody

### Responses Field
- At least one response code is required
- Common pattern: include a default response
- HTTP status codes are strings or integers (e.g., "200" or 200)

## Proposed New Rules

```yaml
- id: OAS31.OPERATION.DUPLICATE_OPERATION_ID
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#operation-object"
  description: "operationId must be unique among all operations in the API"
  status: proposed

- id: OAS31.OPERATION.MISSING_RESPONSES
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#operation-object"
  description: "Operation must contain a responses field with at least one response"
  status: proposed

- id: OAS31.OPERATION.DUPLICATE_PARAMETERS
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#operation-object"
  description: "Operation parameters list must not contain duplicate (name, location) combinations"
  status: proposed

- id: OAS31.OPERATION.REQUEST_BODY_WITH_GET_METHOD
  oas_version: "3.1"
  level: SHOULD NOT
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#operation-object"
  description: "Operation should not have requestBody with GET, HEAD, or DELETE methods"
  status: proposed

- id: OAS31.OPERATION.INVALID_TAG_REFERENCE
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#operation-object"
  description: "Operation tags must reference tags defined at the OpenAPI object level"
  status: proposed
```

## Test Cases Needed

### PASS cases:
1. Operation with unique operationId
2. Operation with responses field containing at least one response
3. Operation with unique parameters
4. POST operation with requestBody
5. Operation with tags that reference top-level tags
6. GET operation without requestBody
7. Operation with security override (empty array)
8. Operation with servers override

### FAIL cases:
1. Two operations with identical operationId
2. Operation missing responses field
3. Operation with empty responses object
4. Operation with duplicate (name, location) parameters
5. GET operation with requestBody (SHOULD NOT - warning)
6. Operation with tag that doesn't exist at top level

### WARN cases:
1. Operation with requestBody on GET/HEAD/DELETE methods
2. Operation marked as deprecated (informational to users)

## Related Sections

- **Path Item Object** (Section 4.8.9): Defines parameter inheritance and overriding behavior
- **Parameter Object** (Section 4.8.12): Defines parameter structure and validation
- **Request Body Object** (Section 4.8.13): Defines request body structure
- **Response Object** (Section 4.8.14): Defines response structure and requirements
- **Security Requirement Object** (Section 4.8.18): Defines security scheme references
- **Server Object** (Section 4.8.15): Defines server URL configuration
- **Callback Object** (Section 4.8.22): Defines out-of-band callback structure
- **Specification Extensions** (Section 4.9): Defines `x-` prefix pattern for extensions
