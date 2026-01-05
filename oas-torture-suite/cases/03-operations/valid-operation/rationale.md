# Valid Complete Operation

## Purpose
Validates a complete, well-formed operation object.

## Specification Reference
OpenAPI 3.1 Specification Section 4.7.13 (Operation Object):
> Describes a single API operation on a path.

## Test Case
This test case provides an OAS document with a complete GET operation including:
- operationId (optional but recommended)
- summary and description
- parameters
- responses with content and schema

## Expected Behavior
Validators MUST report PASS outcome. All operation rules are satisfied.

## Related Test Cases
- `operation-no-responses` (FAIL): Tests missing responses field
- `duplicate-operationId` (FAIL): Tests duplicate operationId
