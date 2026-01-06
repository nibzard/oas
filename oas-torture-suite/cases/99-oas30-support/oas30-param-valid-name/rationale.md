# Valid Parameter Name

## Purpose
Validates that parameters with valid name fields are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Parameter Object:
> The name field is REQUIRED and used to identify the parameter.

## Test Case
This test case provides an OAS 3.0 document with query parameters that have valid name fields (limit, offset).

## Expected Behavior
Validators MUST accept this document without reporting OAS30.PARAMETER.MISSING_NAME errors.

## Related Test Cases
- `oas30-param-missing-name` (FAIL): Tests missing name field
