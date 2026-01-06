# Test Case: Duplicate Operation ID

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where multiple operations have the same `operationId`.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#operation-object):

> "The list of operations MUST NOT contain duplicate `operationId` values."

This is a normative MUST requirement. Each `operationId` MUST be unique among all operations in the API.

## Expected Behavior
The validator MUST:
1. Detect that multiple operations have the same `operationId`
2. Emit an error with code `OAS30.OPERATION.DUPLICATE_OPERATION_ID`
3. Report the location of one of the duplicate operations
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- Two operations with the same `operationId: getUsers`

This represents a malformed OpenAPI 3.0 document where `operationId` values are not unique.
