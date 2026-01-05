# Valid Header Parameter

## Purpose
Validates a properly defined header parameter.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.12 (Parameter Object):
> For `in: header`, the parameter is passed in the HTTP header.

## Test Case
This test case provides an OAS document with a valid header parameter named `Authorization` with required flag.

## Expected Behavior
Validators MUST report PASS outcome. The header parameter has all required fields and valid values.

## Related Test Cases
- `valid-query-param` (PASS): Tests query parameter
- `valid-cookie-param` (PASS): Tests cookie parameter
