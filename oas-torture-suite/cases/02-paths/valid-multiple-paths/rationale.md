# Valid Multiple Paths

## Purpose
Validates that a document with multiple path items is valid.

## Specification Reference
OpenAPI 3.1 Specification Section 4.7.3 (Paths Object):
> The Paths Object is a mapping between a path pattern and the corresponding Path Item Object.

## Test Case
This test case provides an OAS document with three path items: `/users`, `/posts`, and `/comments`. Each has a minimal GET operation.

## Expected Behavior
Validators MUST report PASS outcome. Multiple path items are allowed and valid.

## Related Test Cases
- `valid-empty-paths` (PASS): Tests empty paths object
- `valid-one-path` (PASS): Tests single path item
