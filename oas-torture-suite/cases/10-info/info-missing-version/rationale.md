# Info Object Missing `version` Field

## Purpose
Validates that the Info Object `version` field is REQUIRED.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.2 (Info Object):
> The `version` field is REQUIRED and MUST be a non-empty string.

## Test Case
This test case provides an OAS document with an Info Object that is missing the required `version` field. The Info Object contains only the `title` field, which demonstrates that `version` is independently required (not just "info must have something").

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.INFO.MISSING_VERSION` when the Info Object `version` field is missing. The error location should point to `#/info` or `#/info/version`.

## Related Test Cases
- `info-missing-title` (FAIL): Tests missing `title` field
- (Future) `info-valid` (PASS): Contains all required Info Object fields
