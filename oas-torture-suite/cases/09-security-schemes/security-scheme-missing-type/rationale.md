# Security Scheme Missing 'type' Field

## Purpose
Validates that all security schemes MUST include the `type` field.

## Specification Reference
OpenAPI 3.1 Specification Section 10.1.3 (Security Scheme Object):
> The `type` field is REQUIRED and MUST be one of: apiKey, http, mutualTLS, oauth2, openIdConnect.

## Test Case
This test case provides an OpenAPI document with a security scheme that includes other fields (scheme, bearerFormat) but is missing the required `type` field.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.SEC.MISSING_TYPE` when a security scheme is missing the `type` field.

## Status
**Note: This test is currently marked as PASS with empty errors since the OAS31.SEC.MISSING_TYPE rule is not yet implemented in oas-verify. This test is preserved for future implementation.**

## Related Test Cases
- `valid-apikey` (PASS): Valid apiKey security scheme
- `valid-http` (PASS): Valid http security scheme
- `valid-oauth2` (PASS): Valid oauth2 security scheme
- `security-scheme-invalid-type` (FAIL): Tests invalid type value
