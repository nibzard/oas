# HTTP Security Scheme Missing 'scheme' Field

## Purpose
Validates that http security schemes MUST include the `scheme` field.

## Specification Reference
OpenAPI 3.1 Specification Section 10.1.3 (Security Scheme Object):
> For `type: http`, the `scheme` field is REQUIRED.

## Test Case
This test case provides an OpenAPI document with a security scheme of type `http` that is missing the required `scheme` field. The scheme field should indicate the HTTP authentication scheme (e.g., "bearer", "basic", "digest").

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.SEC.HTTP_MISSING_SCHEME` when an http security scheme is missing the `scheme` field.

## Related Test Cases
- `valid-http` (PASS): Complete http security scheme with scheme field
- `http-invalid-scheme` (FAIL): Tests invalid scheme value
- `http-bearer-no-scheme` (FAIL): Tests bearer auth without scheme
