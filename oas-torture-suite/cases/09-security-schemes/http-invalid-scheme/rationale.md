# HTTP Security Scheme with Unknown Scheme

## Purpose
Tests an HTTP security scheme with an unknown/unsupported scheme value.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.17 (Security Scheme Object):
> For `type: http`, the `scheme` field is REQUIRED.
> Common schemes include `bearer` and `basic`.

Note: The spec does not strictly enumerate allowed scheme values, only mentioning "common" schemes. This is an intentional flexibility point.

## Test Case
This test case provides an OAS document with an HTTP security scheme using `unknown` as the scheme value. While not a standard scheme, the spec allows for custom schemes.

## Expected Behavior
Validators MUST report PASS outcome. The spec requires the scheme field to be present but does not restrict its value to a known set. Validators MAY issue a WARNING for non-standard schemes.

## Related Test Cases
- `http-no-scheme` (FAIL): Tests missing scheme field
- `valid-http` (PASS): Tests standard HTTP schemes
