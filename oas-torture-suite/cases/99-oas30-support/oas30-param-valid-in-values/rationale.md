# Valid Parameter Location Values

## Purpose
Validates that parameter in values are from the allowed set.

## Specification Reference
OpenAPI 3.0 Specification Section Parameter Object:
> The in field MUST be one of: query, header, path, or cookie.

## Test Case
This test case provides an OAS 3.0 document with all valid parameter locations: path, header, query, and cookie.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.PARAMETER.INVALID_IN_VALUE errors.

## Related Test Cases
- `oas30-param-invalid-in` (FAIL): Tests invalid in value
