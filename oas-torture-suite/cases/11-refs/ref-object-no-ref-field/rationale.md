# Reference Object Without $ref Field

## Purpose
Validates that Reference Objects must contain a $ref field.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.12 (Reference Object):
> Reference Object must contain a $ref field. The $ref field is REQUIRED in a Reference Object.

## Test Case
This test case provides an OpenAPI document with a schema object that appears to be intended as a Reference Object (contains only a summary field, which is allowed alongside $ref) but is missing the required $ref field.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.REF.MISSING_REF_FIELD` when a Reference Object does not contain the $ref field.

## Related Test Cases
- `valid-local-ref` (PASS): Valid Reference Object with $ref
- `valid-ref-only` (PASS): Valid Reference Object with only $ref
- `ref-with-sibling-fields` (FAIL): Reference Object with illegal sibling fields