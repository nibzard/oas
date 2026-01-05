# Missing Root `info` Field

## Purpose
Validates that the OpenAPI document root `info` field is REQUIRED.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.1 (OpenAPI Object):
> The `info` field is REQUIRED and must be an Info Object.

## Test Case
This test case provides an OAS document that is missing the root `info` field. The document contains `openapi` and `paths` fields but lacks the required `info` metadata.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.STRUCT.MISSING_INFO` when the root `info` field is missing.

## Related Test Cases
- `valid-minimal-document` (PASS): Contains all required root fields
- `missing-root-openapi` (FAIL): Tests missing `openapi` field
- `missing-root-paths` (FAIL): Tests missing `paths` field
