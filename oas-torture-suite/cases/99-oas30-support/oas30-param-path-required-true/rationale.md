# Path Parameter With Required=True

## Purpose
Validates that path parameters with required=true are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Parameter Object:
> For parameters in path, the required field is REQUIRED and MUST be true.

## Test Case
This test case provides an OAS 3.0 document with path parameters that correctly have required=true.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.PARAMETER.PATH_REQUIRED_MUST_BE_TRUE errors.

## Related Test Cases
- `oas30-param-path-required-false` (FAIL): Tests path parameter with required=false
- `oas30-param-path-required-missing` (FAIL): Tests path parameter missing required field
