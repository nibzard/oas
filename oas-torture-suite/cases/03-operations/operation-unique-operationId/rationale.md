# Unique Operation IDs

## Purpose
Validates that unique operationId values across all operations are valid.

## Specification Reference
OpenAPI 3.1 Specification Section 4.7.13 (Operation Object):
> The `operationId` MUST be unique among all operations in the API.

## Test Case
This test case provides an OAS document with three operations, each having a unique operationId: `listUsers`, `createUser`, and `getUser`.

## Expected Behavior
Validators MUST report PASS outcome. All operationId values are unique.

## Related Test Cases
- `duplicate-operationId` (FAIL): Tests duplicate operationId values
