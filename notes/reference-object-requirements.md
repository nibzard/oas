# Reference Object / $ref Usage Requirements Extraction

Extracted from OpenAPI 3.1 Specification Section 4.8.23
Spec URL: https://spec.openapis.org/oas/v3.1.0.html#reference-object

## Reference Object Requirements (Section 4.8.23)

### 1. $ref field is REQUIRED
- **Requirement**: The `$ref` field is REQUIRED in a Reference Object
- **Level**: REQUIRED
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#reference-object
- **Validation**: Every Reference Object must contain a `$ref` field
- **Proposed Rule ID**: `OAS31.REF.MISSING_REF_FIELD`

### 2. $ref value MUST be a URI
- **Requirement**: The `$ref` string value contains a URI [RFC3986], which identifies the location of the value being referenced
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#reference-object
- **Validation**: The `$ref` value must be a valid URI (absolute or relative)
- **Proposed Rule ID**: `OAS31.REF.INVALID_URI`

### 3. $ref MUST reference the correct object type
- **Requirement**: When used in specific contexts (e.g., Path Item Object), the referenced structure MUST be in the form of the expected object type
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-item-object (and applicable to all contexts)
- **Validation**: The target of `$ref` must match the expected object type for the context
- **Note**: This applies to all contexts where Reference Objects are used (parameters, responses, schemas, etc.)
- **Proposed Rule ID**: `OAS31.REF.INVALID_TARGET_TYPE`

### 4. Reference Objects cannot be extended with additional properties
- **Requirement**: This object cannot be extended with additional properties and any properties added SHALL be ignored
- **Level**: SHALL NOT
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#reference-object
- **Validation**: Additional properties beyond `$ref`, `summary`, and `description` must be ignored
- **Note**: This restriction differs from Schema Objects that contain a `$ref` keyword
- **Proposed Rule ID**: `OAS31.REF.ADDITIONAL_PROPERTIES`

### 5. summary field SHOULD override referenced component
- **Requirement**: A short summary which by default SHOULD override that of the referenced component
- **Level**: SHOULD
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#reference-object
- **Validation**: If present, the summary field takes precedence over the referenced component's summary
- **Note**: If the referenced object-type does not allow a `summary` field, this field has no effect
- **Proposed Rule ID**: `OAS31.REF.SUMMARY_OVERRIDE`

### 6. description field SHOULD override referenced component
- **Requirement**: A description which by default SHOULD override that of the referenced component
- **Level**: SHOULD
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#reference-object
- **Validation**: If present, the description field takes precedence over the referenced component's description
- **Note**: If the referenced object-type does not allow a `description` field, this field has no effect
- **Proposed Rule ID**: `OAS31.REF.DESCRIPTION_OVERRIDE`

### 7. description field MAY contain CommonMark
- **Requirement**: The description field MAY contain CommonMark syntax for rich text representation
- **Level**: MAY
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#reference-object
- **Validation**: Informational - if present, should validate CommonMark syntax

### 8. Reference Objects vs Schema Objects with $ref
- **Requirement**: Note that the restriction on additional properties is a difference between Reference Objects and Schema Objects that contain a `$ref` keyword
- **Level**: MUST (behavioral)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#reference-object
- **Validation**: Schema Objects with `$ref` keyword can have additional properties; Reference Objects cannot
- **Note**: This is a key architectural distinction in the specification

## $ref Resolution Requirements (Section 4.6)

### 9. Relative references use referring document as Base URI
- **Requirement**: Relative references, including those in Reference Objects, PathItem Object `$ref` fields, Link Object `operationRef` fields and Example Object `externalValue` fields, are resolved using the referring document as the Base URI according to RFC3986 Section 5.2
- **Level**: MUST (behavioral)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#relative-references-in-uris
- **Validation**: Behavioral - resolution rules for relative references
- **Proposed Rule ID**: `OAS31.REF.INVALID_RESOLUTION`

### 10. Fragment identifiers SHOULD be JSON Pointers
- **Requirement**: If a URI contains a fragment identifier, then the fragment SHOULD be interpreted as a JSON-Pointer as per RFC6901
- **Level**: SHOULD
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#relative-references-in-uris
- **Validation**: If fragment is present, it should be a valid JSON Pointer
- **Note**: Applies when the representation of the referenced document is JSON or YAML
- **Proposed Rule ID**: `OAS31.REF.INVALID_FRAGMENT`

### 11. Schema Object $ref uses nearest parent $id
- **Requirement**: Relative references in Schema Objects, including any that appear as `$id` values, use the nearest parent `$id` as a Base URI
- **Level**: MUST (behavioral)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#relative-references-in-uris
- **Validation**: Schema Object references follow JSON Schema resolution rules
- **Note**: If no parent schema contains an `$id`, then the Base URI MUST be determined according to RFC3986 Section 5.1

## Context-Specific $ref Requirements

### Path Item Object (Section 4.8.9)
### 12. Path Item $ref with other fields has undefined behavior
- **Requirement**: In case a Path Item Object field appears both in the defined object and the referenced object, the behavior is undefined
- **Level**: MUST NOT (constraint)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#path-item-object
- **Validation**: Should warn if both $ref and other fields are present
- **Note**: Applies to Path Item Object specifically, but pattern is relevant for other contexts
- **Proposed Rule ID**: `OAS31.PATH_ITEM.REF_WITH_FIELDS`

### Link Object (Section 4.8.20)
### 13. operationRef MUST point to Operation Object
- **Requirement**: The `operationRef` field MUST point to an Operation Object
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#link-object
- **Validation**: operationRef must resolve to a valid Operation Object
- **Proposed Rule ID**: `OAS31.LINK.INVALID_OPERATION_REF`

### 14. operationRef and operationId are mutually exclusive
- **Requirement**: The `operationRef` field is mutually exclusive of the `operationId` field
- **Level**: MUST (constraint)
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#link-object
- **Validation**: Cannot have both operationRef and operationId in the same Link Object
- **Proposed Rule ID**: `OAS31.LINK.MUTUALLY_EXCLUSIVE_REF`

### 15. Linked operation MUST be identified
- **Requirement**: A linked operation MUST be identified using either an `operationRef` or `operationId`
- **Level**: MUST
- **Spec Reference**: https://spec.openapis.org/oas/v3.1.0.html#link-object
- **Validation**: Link Object must have either operationRef or operationId
- **Proposed Rule ID**: `OAS31.LINK.MISSING_IDENTIFIER`

## Summary Table

| Rule | Level | Testable | Status |
|------|-------|----------|--------|
| $ref field is required | REQUIRED | Yes | New rule needed |
| $ref value must be a URI | MUST | Yes | New rule needed |
| $ref must target correct object type | MUST | Yes | New rule needed |
| Reference Objects cannot have additional properties | SHALL NOT | Yes | New rule needed |
| summary SHOULD override referenced | SHOULD | No | Behavioral |
| description SHOULD override referenced | SHOULD | No | Behavioral |
| description MAY contain CommonMark | MAY | Yes | New rule needed |
| Relative refs use referring doc as Base URI | MUST | No | Behavioral |
| Fragment SHOULD be JSON Pointer | SHOULD | Yes | New rule needed |
| Schema $ref uses nearest parent $id | MUST | No | Behavioral |
| Path Item $ref with fields undefined | MUST NOT | Yes | New rule needed |
| operationRef MUST point to Operation Object | MUST | Yes | New rule needed |
| operationRef and operationId mutually exclusive | MUST | Yes | New rule needed |
| Linked operation MUST be identified | MUST | Yes | New rule needed |

## Notes for Implementation

### Reference Object Structure
A Reference Object can only contain three fields:
- `$ref` (required) - the URI reference
- `summary` (optional) - overrides referenced component's summary
- `description` (optional) - overrides referenced component's description

### Reference Resolution Rules
1. **Reference Objects** (Path Item, Parameter, Response, etc.):
   - Use the referring document as the Base URI (RFC 3986 Section 5.2)
   - Fragments SHOULD be JSON Pointers (RFC 6901)

2. **Schema Objects with $ref**:
   - Use nearest parent `$id` as Base URI (JSON Schema rules)
   - If no parent `$id`, use RFC 3986 Section 5.1

### URI Examples
From spec examples:
- `#/components/schemas/Pet` - internal reference with JSON Pointer fragment
- `Pet.json` - relative file reference
- `definitions.json#/Pet` - relative file with JSON Pointer fragment
- `https://gigantic-server.com/schemas/Monster/schema.json` - absolute URL reference

### Reference Object vs Schema Object with $ref
This is a critical distinction:

**Reference Object**:
- Only 3 allowed fields: `$ref`, `summary`, `description`
- Cannot be extended with additional properties
- Used for: Path Items, Parameters, Responses, Examples, Links, Headers, Callbacks, Request Bodies, Security Schemes

**Schema Object with $ref**:
- `$ref` is one of many possible keywords
- Can have additional properties alongside `$ref`
- Follows JSON Schema composition rules

### Path Item $ref Behavior
The spec explicitly states that behavior is "undefined" when both $ref and other fields are present in a Path Item Object. This is a SHOULD NOT level constraint - tools should warn about this pattern.

### Link Object Reference Rules
Links can reference operations in two ways:
1. `operationRef` - URI reference to an operation (preferred for external refs)
2. `operationId` - string name of an operation (only works if operationId is defined)

These are mutually exclusive and one must be present.

## Proposed New Rules

```yaml
# Reference Object rules
- id: OAS31.REF.MISSING_REF_FIELD
  oas_version: "3.1"
  level: REQUIRED
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#reference-object"
  description: "Reference Object must contain a $ref field"
  status: proposed

- id: OAS31.REF.INVALID_URI
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#reference-object"
  description: "Reference Object $ref value must be a valid URI"
  status: proposed

- id: OAS31.REF.INVALID_TARGET_TYPE
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#reference-object"
  description: "Reference Object $ref must point to the expected object type for the context"
  status: proposed

- id: OAS31.REF.ADDITIONAL_PROPERTIES
  oas_version: "3.1"
  level: SHALL NOT
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#reference-object"
  description: "Reference Object shall not have additional properties beyond $ref, summary, and description"
  status: proposed

- id: OAS31.REF.INVALID_FRAGMENT
  oas_version: "3.1"
  level: SHOULD
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#relative-references-in-uris"
  description: "URI fragment identifiers should be valid JSON Pointers"
  status: proposed

# Link Object rules
- id: OAS31.LINK.INVALID_OPERATION_REF
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#link-object"
  description: "Link Object operationRef must point to a valid Operation Object"
  status: proposed

- id: OAS31.LINK.MUTUALLY_EXCLUSIVE_REF
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#link-object"
  description: "Link Object operationRef and operationId fields are mutually exclusive"
  status: proposed

- id: OAS31.LINK.MISSING_IDENTIFIER
  oas_version: "3.1"
  level: MUST
  spec_ref: "https://spec.openapis.org/oas/v3.1.0.html#link-object"
  description: "Link Object must have either operationRef or operationId to identify the linked operation"
  status: proposed
```

## Test Cases Needed

### PASS cases:
1. Reference Object with valid internal $ref (`#/components/schemas/Pet`)
2. Reference Object with valid relative file $ref (`Pet.json`)
3. Reference Object with valid absolute URL $ref
4. Reference Object with $ref and summary override
5. Reference Object with $ref and description override
6. Link Object with operationRef pointing to valid operation
7. Link Object with operationId pointing to valid operation
8. Multiple Reference Objects in different contexts (parameters, responses, etc.)

### FAIL cases:
1. Reference Object missing $ref field
2. Reference Object with $ref value that is not a valid URI
3. Reference Object with additional properties beyond the allowed three
4. $ref pointing to non-existent location (broken reference)
5. $ref pointing to wrong object type (e.g., Path Item $ref pointing to a Schema)
6. Link Object with both operationRef and operationId
7. Link Object with neither operationRef nor operationId
8. Link Object with operationRef pointing to non-Operation Object

### WARN cases:
1. Path Item Object with both $ref and other fields present
2. URI reference with fragment that is not a valid JSON Pointer
3. Reference Object that cannot be resolved (circular reference, external unreachable)

## Related Sections

- **Relative References in URIs** (Section 4.6): Defines reference resolution rules
- **Schema Object** (Section 4.8.24): Defines Schema Object $ref behavior (different from Reference Object)
- **Path Item Object** (Section 4.8.9): Defines Path Item $ref usage
- **Link Object** (Section 4.8.20): Defines Link operationRef usage
- **Components Object** (Section 4.8.7): Defines reusable components that are common $ref targets
- **RFC 3986**: URI Generic Syntax
- **RFC 6901**: JSON Pointer specification
