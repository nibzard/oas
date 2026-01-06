# Valid API Key With In

## Purpose
Validates that apiKey security schemes with in fields are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Security Scheme Object:
> For type: apiKey, the in field is REQUIRED and MUST be one of: query, header, or cookie.

## Test Case
This test case provides an OAS 3.0 document with three apiKey security schemes, using all valid in values: header, query, and cookie.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.SEC.APIKEY_MISSING_IN errors.

## Related Test Cases
- FAIL case would test missing in field or invalid in value
