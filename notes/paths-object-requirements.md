# Paths Object and Path Item Object Requirements Extraction

Extracted from OpenAPI 3.1 Specification Sections 4.8.8 and 4.8.9
Spec URLs:
- https://spec.openapis.org/oas/v3.1.0.html#paths-object
- https://spec.openapis.org/oas/v3.1.0.html#path-item-object

## Paths Object Requirements (Section 4.8.8)

### 1. Path field names MUST begin with forward slash
- **Requirement**: Every path field name MUST begin with a forward slash (`/`)
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#paths-object
- **Validation**: Check each patterned field key starts with `/`
- **Proposed Rule ID**: `OAS31.PATHS.MISSING_LEADING_SLASH`

### 2. Path templating is allowed
- **Requirement**: Path templating using `{variable}` syntax is allowed in path names
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#paths-object
- **Validation**: Validate template expressions (see Section 3.2 Path Templating)
- **Note**: Templates are delimited by curly braces and mark replaceable sections

### 3. Path matching: concrete before templated
- **Requirement**: When matching URLs, concrete (non-templated) paths would be matched before their templated counterparts
- **Level**: SHOULD (behavioral)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#paths-object
- **Validation**: Tooling behavior - not a validation rule
- **Example**: `/pets/mine` matches before `/pets/{petId}`

### 4. Identical templated paths MUST NOT exist
- **Requirement**: Templated paths with the same hierarchy but different templated names MUST NOT exist as they are identical
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#paths-object
- **Validation**: Detect paths with same structure but different template variable names
- **Example**: `/pets/{petId}` and `/pets/{name}` are identical and invalid
- **Proposed Rule ID**: `OAS31.PATHS.DUPLICATE_TEMPLATE_PATHS`

### 5. Paths MAY be empty
- **Requirement**: The Paths MAY be empty, due to Access Control List (ACL) constraints
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#paths-object (and 4.10)
- **Validation**: Empty paths object is valid
- **Note**: Used for security filtering to indicate user is at right place but cannot access documentation

### 6. Path appending to server URL
- **Requirement**: The path is appended (no relative URL resolution) to the expanded URL from the Server Object's url field
- **Level**: MUST (behavioral)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#paths-object
- **Validation**: Behavioral - not a validation rule
- **Note**: Simple string concatenation, not RFC 3986 path resolution

### 7. Specification Extensions
- **Requirement**: This object MAY be extended with Specification Extensions
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#paths-object
- **Validation**: Extensions must follow `x-` prefix pattern (defined in Section 4.9)

## Path Item Object Requirements (Section 4.8.9)

### 1. $ref MUST reference Path Item Object
- **Requirement**: If $ref is present, the referenced structure MUST be in the form of a Path Item Object
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-item-object
- **Validation**: Check that $ref resolves to a valid Path Item Object structure
- **Proposed Rule ID**: `OAS31.PATH_ITEM.INVALID_REF`

### 2. $ref field conflict behavior
- **Requirement**: In case a Path Item Object field appears both in the defined object and the referenced object, the behavior is undefined
- **Level**: MUST NOT (constraint)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-item-object
- **Validation**: Should warn if both $ref and other fields are present (though not explicitly prohibited)
- **Proposed Rule ID**: `OAS31.PATH_ITEM.REF_WITH_FIELDS`

### 3. Path Item MAY be empty
- **Requirement**: A Path Item MAY be empty, due to ACL constraints
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-item-object (and 4.10)
- **Validation**: Empty Path Item Object is valid
- **Note**: Path is exposed to viewer but operations/parameters are not visible

### 4. parameters list MUST NOT contain duplicates
- **Requirement**: The parameters list MUST NOT include duplicated parameters. A unique parameter is defined by a combination of a name and location
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-item-object
- **Validation**: Check for duplicate (name, location) pairs in parameters array
- **Proposed Rule ID**: `OAS31.PATH_ITEM.DUPLICATE_PARAMETERS`

### 5. parameters can be overridden at operation level
- **Requirement**: Parameters defined at Path Item level can be overridden at the operation level, but cannot be removed there
- **Level**: MUST (behavioral)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-item-object
- **Validation**: Behavioral - operations inherit parameters unless explicitly overridden
- **Note**: Removal is not possible at operation level

### 6. Operation fields (HTTP methods)
- **Requirement**: Each operation field (get, put, post, delete, options, head, patch, trace) MUST contain a valid Operation Object if present
- **Level**: MUST (when present)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-item-object
- **Validation**: Each method field must be a valid Operation Object
- **Note**: Delegated to Operation Object validation rules

### 7. description field MAY contain CommonMark
- **Requirement**: The description field MAY contain CommonMark syntax for rich text representation
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-item-object
- **Validation**: Informational - if present, should validate CommonMark syntax

### 8. servers field
- **Requirement**: The servers field MAY contain an alternative server array to service all operations in this path
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-item-object
- **Validation**: If present, must be an array of valid Server Objects
- **Note**: Overrides root-level servers for this path

### 9. Specification Extensions
- **Requirement**: This object MAY be extended with Specification Extensions
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-item-object
- **Validation**: Extensions must follow `x-` prefix pattern (defined in Section 4.9)

## Path Templating Requirements (Section 3.2)

### 10. Template expressions MUST correspond to path parameters
- **Requirement**: Each template expression in the path MUST correspond to a path parameter that is included in the Path Item itself and/or in each of the Path Item's Operations
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-templating
- **Validation**: For each `{variable}` in path, ensure matching parameter exists
- **Exception**: Empty path items (ACL constraints) don't require matching parameters
- **Proposed Rule ID**: `OAS31.PATHS.UNDEFINED_PATH_PARAMETER`

### 11. Path parameter values MUST NOT contain unreserved characters
- **Requirement**: The value for path parameters MUST NOT contain any unescaped "generic syntax" characters: `/`, `?`, or `#`
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-templating
- **Validation**: Runtime validation - not static document validation
- **Note**: This is a runtime constraint per RFC 3986

## Summary Table

| Rule | Level | Testable | Status |
|------|-------|----------|--------|
| Path names must begin with `/` | MUST | Yes | New rule needed |
| Path templating allowed | MAY | Yes | New rule needed |
| Concrete paths match before templated | SHOULD | No | Behavioral |
| Identical templated paths prohibited | MUST | Yes | New rule needed |
| Paths may be empty | MAY | Yes | New rule needed |
| Path appends to server URL | MUST | No | Behavioral |
| $ref must point to Path Item Object | MUST | Yes | New rule needed |
| $ref with other fields undefined | MUST NOT | Yes | New rule needed |
| Path Item may be empty | MAY | Yes | New rule needed |
| Path Item parameters must be unique | MUST | Yes | New rule needed |
| Parameters can be overridden | MUST | No | Behavioral |
| Template expressions need parameters | MUST | Yes | New rule needed |

## Notes for Implementation

### Path Templating Validation
1. **Template syntax**: Variables are enclosed in curly braces `{variableName}`
2. **Parameter matching**: Each template variable must have a corresponding `parameter` definition with:
   - `name` matching the variable name (case-sensitive)
   - `in: "path"` (required for path parameters)
   - `required: true` (required for path parameters)

3. **Empty Path Item exception**: If a Path Item is empty (no operations), the parameter matching requirement is relaxed per Section 3.2

### Duplicate Path Detection
Two paths are considered identical if they have the same structure with different template variable names:
- `/pets/{petId}` ≡ `/pets/{name}` (identical - same hierarchy)
- `/pets/{petId}` ≠ `/pets/{petId}/info` (different hierarchy)

Algorithm: Normalize by replacing template variables with a placeholder, then compare

### Parameter Uniqueness
- Parameters are unique by combination of `(name, location)` where `location` is the `in` field value
- Case-sensitive comparison for names
- Locations: `query`, `header`, `path`, `cookie`

### Reference Conflicts
- The spec says behavior is "undefined" when both $ref and fields are present
- Recommend WARNING-level validation when both are present
- Some tooling might merge, some might error, some might ignore - implementation-defined

## Proposed New Rules

```yaml
# Paths Object rules
- id: OAS31.PATHS.MISSING_LEADING_SLASH
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#paths-object"
  description: "Path field names must begin with a forward slash"
  status: proposed

- id: OAS31.PATHS.DUPLICATE_TEMPLATE_PATHS
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#paths-object"
  description: "Templated paths with same hierarchy but different names must not exist"
  status: proposed

- id: OAS31.PATHS.UNDEFINED_PATH_PARAMETER
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#path-templating"
  description: "Each path template expression must correspond to a path parameter in the Path Item or Operations"
  status: proposed

# Path Item Object rules
- id: OAS31.PATH_ITEM.INVALID_REF
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#path-item-object"
  description: "Path Item $ref must reference a valid Path Item Object structure"
  status: proposed

- id: OAS31.PATH_ITEM.REF_WITH_FIELDS
  oas_version: "3.1"
  level: SHOULD
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#path-item-object"
  description: "Path Item should not have both $ref and other fields (behavior is undefined)"
  status: proposed

- id: OAS31.PATH_ITEM.DUPLICATE_PARAMETERS
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#path-item-object"
  description: "Path Item parameters list must not contain duplicate (name, location) combinations"
  status: proposed
```

## Test Cases Needed

### PASS cases:
1. Path with valid template and matching parameter
2. Path with multiple templates and all parameters defined
3. Empty Paths object (ACL scenario)
4. Empty Path Item object (ACL scenario)
5. Path Item with unique parameters
6. Concrete path alongside templated path
7. Path Item with only $ref
8. Path Item with operations and parameters

### FAIL cases:
1. Path field without leading slash (e.g., `pets` instead of `/pets`)
2. Path with template but no corresponding parameter
3. Duplicate templated paths: `/pets/{petId}` and `/pets/{name}`
4. Path Item parameters with duplicate (name, location) pairs
5. $ref pointing to non-Path-Item structure
6. Path template with parameter defined but not `in: path`

### WARN cases:
1. Path Item with both $ref and other fields present
2. Path with ambiguous matching (e.g., `/{entity}/me` and `/books/{id}`)

## Related Sections

- **Path Templating** (Section 3.2): Defines template expression syntax and parameter matching rules
- **Parameter Object** (Section 4.8.12): Defines path parameter requirements
- **Operation Object** (Section 4.8.10): Defines operation-level parameter override behavior
- **Reference Object** (Section 4.8.23): Defines $ref resolution rules
- **Specification Extensions** (Section 4.9): Defines `x-` prefix pattern for extensions
