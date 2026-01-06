# API Key Security Scheme Missing 'in' Field

## Purpose
Validates that apiKey security schemes MUST include the `in` field.

## Specification Reference
OpenAPI 3.1 Specification Section 10.1.3 (Security Scheme Object):
> For `type: apiKey`, the `in` field is REQUIRED and MUST be one of: query, header, or cookie.

## Test Case
This test case provides an OpenAPI document with a security scheme of type `apiKey` that includes the `name` field but is missing the required `in` field.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.SEC.APIKEY_MISSING_IN` when an apiKey security scheme is missing the `in` field.

## Related Test Cases
- `valid-apikey` (PASS): Complete apiKey security scheme with all required fields
- `apikey-missing-name` (FAIL): Tests missing `name` field
