# Valid Query Parameter

## Purpose
Validates a properly defined query parameter.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.12 (Parameter Object):
> For `in: query`, the parameter is passed in the URL query string.

## Test Case
This test case provides an OAS document with a valid query parameter named `limit` with optional schema and default value.

## Expected Behavior
Validators MUST report PASS outcome. The parameter has all required fields (`name`, `in`) and valid values.

## Related Test Cases
- `valid-header-param` (PASS): Tests header parameter
- `valid-cookie-param` (PASS): Tests cookie parameter
- `parameter-missing-name` (FAIL): Tests missing name field
- `parameter-missing-in` (FAIL): Tests missing in field
