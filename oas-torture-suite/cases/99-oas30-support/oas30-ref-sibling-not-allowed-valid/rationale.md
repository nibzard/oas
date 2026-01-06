# Valid Reference Without Sibling Fields

## Purpose
Validates that $ref references without sibling fields are accepted in OAS 3.0.

## Specification Reference
OpenAPI 3.0 Specification Section Reference Object:
> In OAS 3.0, Reference Objects MUST NOT contain any properties other than $ref.

## Test Case
This test case provides an OAS 3.0 document with a valid $ref that contains no sibling fields (only the $ref field is present).

## Expected Behavior
Validators MUST accept this document without reporting OAS30.REF.SIBLING_NOT_ALLOWED errors.

## Related Test Cases
- `oas30-ref-sibling-not-allowed` (FAIL): Tests $ref with invalid sibling fields
