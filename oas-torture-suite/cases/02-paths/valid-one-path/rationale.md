# Valid One Path with GET Operation

## Purpose
Validates that a document with one path containing one GET operation with responses passes validation.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.4 (Paths Object) and Section 4.8.9 (Operation Object):
- Paths Object defines available paths and operations for the API
- Operation Object requires a `responses` field with at least one response
- Response Object requires a `description` field

## Test Case
This test case provides a valid OAS 3.1 document with:
- One path: `/users`
- One HTTP method: GET
- One response: `200` with description

## Expected Behavior
Validators MUST accept this document as valid with no errors. The operation includes the required `responses` field, and the response includes the required `description` field.

## Related Test Cases
- `valid-minimal-document` (PASS): Tests minimal valid document with empty paths
- `missing-operation-responses` (FAIL): Tests missing responses field in operation
