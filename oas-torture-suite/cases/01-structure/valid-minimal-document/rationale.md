# Valid Minimal Document

## Purpose
Validates that a minimal but valid OAS 3.1 document with all required root fields passes validation.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.1 (OpenAPI Object) defines required fields:
- `openapi` (REQUIRED)
- `info` (REQUIRED)
- `paths` or `components` or `webhooks` (at least one REQUIRED)

## Test Case
This test case provides a minimal valid OAS 3.1 document containing all three required root fields.

## Expected Behavior
Validators MUST accept this document as valid with no errors.

## Related Test Cases
- `missing-root-openapi` (FAIL): Tests missing `openapi` field
- `missing-root-info` (FAIL): Tests missing `info` field
- `missing-root-paths` (FAIL): Tests missing `paths` field
