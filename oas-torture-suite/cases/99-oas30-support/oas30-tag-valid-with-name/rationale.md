# Valid Tags With Names

## Purpose
Validates that Tag Objects with name fields are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Tag Object:
> Tag Objects MUST contain a name field.

## Test Case
This test case provides an OAS 3.0 document with three Tag Objects, each having a valid name field (users, posts, admin).

## Expected Behavior
Validators MUST accept this document without reporting OAS30.TAG.MISSING_NAME errors.

## Related Test Cases
- `oas30-tag-missing-name` (FAIL): Tests missing name field
