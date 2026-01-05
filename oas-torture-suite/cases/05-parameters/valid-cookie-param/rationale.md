# Valid Cookie Parameter

## Purpose
Validates a properly defined cookie parameter.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.12 (Parameter Object):
> For `in: cookie`, the parameter is passed as a cookie.

## Test Case
This test case provides an OAS document with a valid cookie parameter named `sessionId` with required flag.

## Expected Behavior
Validators MUST report PASS outcome. The cookie parameter has all required fields and valid values.

## Related Test Cases
- `valid-query-param` (PASS): Tests query parameter
- `valid-header-param` (PASS): Tests header parameter
