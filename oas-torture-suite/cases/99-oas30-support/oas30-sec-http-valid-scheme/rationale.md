# Valid HTTP Scheme With Scheme Field

## Purpose
Validates that http security schemes with scheme fields are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Security Scheme Object:
> For type: http, the scheme field is REQUIRED.

## Test Case
This test case provides an OAS 3.0 document with three http security schemes, each having a valid scheme field (bearer, basic, digest).

## Expected Behavior
Validators MUST accept this document without reporting OAS30.SEC.HTTP_MISSING_SCHEME errors.

## Related Test Cases
- FAIL case would test missing scheme field
