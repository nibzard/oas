# Duplicate operationId Values

## Purpose
Validates that operationId values MUST be unique across all operations in the API.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.9 (Operation Object):
> The `operationId` is an optional unique string used to identify the operation. If provided, these IDs MUST be unique among all operations described in the API.

## Test Case
This test case provides an OAS document with two different operations (GET /users and POST /users) that both use the same `operationId` value "getUsers". This violates the uniqueness requirement for operationId.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.OPERATION.DUPLICATE_OPERATION_ID` when two or more operations in the same API document have the same `operationId` value. The error should point to the location where the duplicate was detected (typically at the paths level).

## Related Test Cases
- `valid-one-path` (PASS): Contains operations with unique operationId values
- `operation-no-responses` (FAIL): Tests missing responses field
