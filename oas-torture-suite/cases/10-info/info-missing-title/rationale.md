# Info Object Missing `title` Field

## Purpose
Validates that the Info Object `title` field is REQUIRED.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.2 (Info Object):
> The `title` field is REQUIRED and MUST be a non-empty string.

## Test Case
This test case provides an OAS document with an Info Object that is missing the required `title` field. The Info Object contains only the `version` field, which demonstrates that `title` is independently required (not just "info must have something").

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.INFO.MISSING_TITLE` when the Info Object `title` field is missing. The error location should point to `#/info` or `#/info/title`.

## Related Test Cases
- (Future) `info-valid` (PASS): Contains all required Info Object fields
- (Future) `info-missing-version` (FAIL): Tests missing `version` field
