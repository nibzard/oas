# Valid Security Scheme Types

## Purpose
Validates that security scheme types are from the allowed set.

## Specification Reference
OpenAPI 3.0 Specification Section Security Scheme Object:
> The type field MUST be one of: apiKey, http, mutualTLS, oauth2, openIdConnect.

## Test Case
This test case provides an OAS 3.0 document with all valid security scheme types: apiKey, http (bearer and basic), mutualTLS, oauth2, and openIdConnect.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.SEC.INVALID_TYPE errors.

## Related Test Cases
- `oas30-sec-invalid-type` (FAIL): Tests invalid type value
