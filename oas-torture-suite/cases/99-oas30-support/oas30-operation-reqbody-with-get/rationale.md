# Test Case: Request Body with GET Method (Should NOT)

## Purpose
Tests that the OpenAPI validator issues a warning when a GET operation has a requestBody. This is a SHOULD NOT requirement, not a MUST, so the document should PASS but with a warning.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#operation-object):

> "A requestBody is not supported for GET or DELETE methods..."

This is a SHOULD NOT requirement. While technically allowed in some cases, it is against best practices and may not be supported by all tools.

## Expected Behavior
The validator MAY:
1. Issue a warning with code `OAS30.OPERATION.REQUEST_BODY_WITH_GET_METHOD`
2. Report the location of the operation
3. Return a PASS outcome (since this is SHOULD NOT, not MUST)

Note: This test shows that the document passes validation but could generate a warning. Some validators may choose to ignore this rule at the SHOULD NOT level.

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A GET operation with a `requestBody` (unusual but not strictly invalid)

This represents an OpenAPI 3.0 document that uses a requestBody with GET, which is discouraged but not strictly prohibited.
