# Missing Root `paths` Field

## Purpose
Validates that the OpenAPI document root `paths` field is REQUIRED.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.1 (OpenAPI Object):
> The `paths` field is REQUIRED and must be a Paths Object.

## Test Case
This test case provides an OAS document that is missing the root `paths` field. The document contains `openapi` and `info` fields but lacks the required `paths` field (and no alternative `components` or `webhooks` fields).

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.STRUCT.MISSING_PATHS` when the root `paths` field is missing and no alternative components/webhooks are present.

## Related Test Cases
- `valid-minimal-document` (PASS): Contains all required root fields
- `missing-root-openapi` (FAIL): Tests missing `openapi` field
- `missing-root-info` (FAIL): Tests missing `info` field
