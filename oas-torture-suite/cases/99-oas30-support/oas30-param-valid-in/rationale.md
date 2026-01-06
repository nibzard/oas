# Valid Parameter Location (in)

## Purpose
Validates that parameters with valid in fields are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Parameter Object:
> The in field is REQUIRED and specifies the parameter location.

## Test Case
This test case provides an OAS 3.0 document with parameters having valid in values: path, header, and query.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.PARAMETER.MISSING_IN errors.

## Related Test Cases
- `oas30-param-missing-in` (FAIL): Tests missing in field
