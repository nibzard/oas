# Valid Encoding Style

## Purpose
Validates that Encoding Objects can contain valid style values for parameter locations.

## Specification Reference
OpenAPI 3.0 Specification Section Encoding Object:
> Encoding style must be valid for the parameter location (path: simple, query: form, etc.).

## Test Case
This test case provides an OAS 3.0 document with parameters using valid encoding styles: simple for path parameters and form for query parameters.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.ENCODING.VALID_STYLE errors.

## Related Test Cases
- FAIL case would test invalid style values for parameter locations
