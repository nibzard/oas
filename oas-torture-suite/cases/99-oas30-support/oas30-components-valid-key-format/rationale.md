# Valid Component Key Format

## Purpose
Validates that component map keys match the required regex pattern.

## Specification Reference
OpenAPI 3.0 Specification Section Components Object:
> Component map keys MUST match the regex pattern ^[a-zA-Z0-9.\-_]+$

## Test Case
This test case provides an OAS 3.0 document with component keys following valid patterns: alphanumeric, dots, hyphens, and underscores (User, UserProfile, user-address, _internal, Api.Error).

## Expected Behavior
Validators MUST accept this document without reporting OAS30.COMPONENTS.INVALID_KEY_FORMAT errors.

## Related Test Cases
- `oas30-components-invalid-key` (FAIL): Tests invalid key format
