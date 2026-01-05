# Missing Root `openapi` Field

## Purpose
Validates that the OpenAPI document root `openapi` field is REQUIRED.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.1 (OpenAPI Object):
> The `openapi` field is REQUIRED and MUST be a string containing the version number of the OpenAPI Specification that the OpenAPI document uses.

## Test Case
This test case provides an OAS document that is missing the root `openapi` field. The document contains `info` and `paths` fields but lacks the required `openapi` version declaration.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.STRUCT.MISSING_OPENAPI` when the root `openapi` field is missing.

## Related Test Cases
- `valid-minimal-document` (PASS): Contains all required root fields including `openapi`
- `missing-root-info` (FAIL): Tests missing `info` field
- `missing-root-paths` (FAIL): Tests missing `paths` field
