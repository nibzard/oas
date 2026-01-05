# Valid Info Object

## Purpose
Validates that a complete Info Object with all fields passes validation.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.2 (Info Object):
> The `title` and `version` fields are REQUIRED and MUST be non-empty strings.

## Test Case
This test case provides an OAS document with a complete Info Object containing:
- Required fields: `title`, `version`
- Optional fields: `description`, `contact`, `license`, `termsOfService`

## Expected Behavior
Validators MUST report PASS outcome. All Info Object rules are satisfied:
- `title` is present and non-empty
- `version` is present and non-empty
- All optional fields are properly formatted

## Related Test Cases
- `info-missing-title` (FAIL): Tests missing `title` field
- `info-missing-version` (FAIL): Tests missing `version` field
