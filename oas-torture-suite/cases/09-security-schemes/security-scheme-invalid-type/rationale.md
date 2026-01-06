# Security Scheme Invalid 'type' Field

## Purpose
Validates that security scheme `type` field MUST be one of the allowed values.

## Specification Reference
OpenAPI 3.1 Specification Section 10.1.3 (Security Scheme Object):
> The `type` field MUST be one of: apiKey, http, mutualTLS, oauth2, openIdConnect.

## Test Case
This test case provides an OpenAPI document with a security scheme that has a `type` field with an invalid value "invalidType" which is not among the allowed types.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.SEC.INVALID_TYPE` when a security scheme's `type` field is not one of the allowed values.

## Related Test Cases
- `valid-apikey` (PASS): Valid apiKey type
- `valid-http` (PASS): Valid http type
- `valid-oauth2` (PASS): Valid oauth2 type
- `security-scheme-missing-type` (FAIL): Tests missing type field