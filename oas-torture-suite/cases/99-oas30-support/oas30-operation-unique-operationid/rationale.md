# Unique Operation IDs

## Purpose
Validates that operationId values are unique across all operations.

## Specification Reference
OpenAPI 3.0 Specification Section Operation Object:
> The operationId MUST be unique among all operations described in the API.

## Test Case
This test case provides an OAS 3.0 document with four operations, each having a unique operationId (getUsers, createUser, getUserById, deleteUser).

## Expected Behavior
Validators MUST accept this document without reporting OAS30.OPERATION.DUPLICATE_OPERATION_ID errors.

## Related Test Cases
- `oas30-operation-duplicate-operationid` (FAIL): Tests duplicate operationId values
