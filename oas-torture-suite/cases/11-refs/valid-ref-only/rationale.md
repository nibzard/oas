# Valid Reference Object with Only $ref

## Purpose
Validates that a Reference Object containing only the `$ref` field (without any sibling properties) is accepted as valid. This tests the positive case for the Reference Object's structural requirements.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.20 (Reference Object):
> The Reference Object is defined by a JSON Schema reference that follows the JSON Schema reference syntax. The $ref string value contains a URI reference to the location of the JSON being referenced. The Reference Object is simple: it has a single property `$ref` - a string URI reference to the location of the JSON being referenced.

OpenAPI 3.1 Specification Section 4.8.20 (Reference Object - Additional Properties):
> This object cannot contain additional properties and the properties it does contain MUST follow the described format.

## Test Case
This test case provides an OAS document with a Reference Object that contains **only** the `$ref` field and no other sibling properties. This is the canonical, correct form of a Reference Object in OpenAPI 3.1.

The document structure:
- Path `/users` with a GET operation
- Response schema uses a Reference Object: `{ "$ref": "#/components/schemas/User" }`
- No additional properties (like `description`, `summary`, etc.) appear alongside `$ref`
- The target schema `User` is properly defined in `components/schemas`

## Expected Behavior
Validators MUST accept this document as valid with outcome PASS. The Reference Object contains only the required `$ref` field, which is the correct and expected structure. No validation errors should be reported.

## Notes
- In OpenAPI 3.1, Reference Objects cannot have sibling properties alongside `$ref`
- This is a stricter requirement compared to OpenAPI 3.0, where certain "helper" properties were allowed
- A Reference Object is defined solely by its `$ref` property pointing to a valid target
- This test validates the minimal, correct form: only `$ref`, no other fields
- The Reference Object must either be pure (only `$ref`) or not be a Reference Object at all

## Related Test Cases
- `ref-with-sibling-fields` (FAIL): Tests Reference Object with illegal sibling properties
- `valid-local-ref` (PASS): Tests a valid local $ref in a broader context
- `ref-missing-dollar-ref` (FAIL): Tests Reference Object missing required $ref field
