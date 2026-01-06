# Valid API Key With Name

## Purpose
Validates that apiKey security schemes with name fields are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Security Scheme Object:
> For type: apiKey, the name field is REQUIRED.

## Test Case
This test case provides an OAS 3.0 document with two apiKey security schemes, each having a valid name field (X-API-Key and custom_auth).

## Expected Behavior
Validators MUST accept this document without reporting OAS30.SEC.APIKEY_MISSING_NAME errors.

## Related Test Cases
- `oas30-sec-apikey-missing-name` (FAIL): Tests missing name field
