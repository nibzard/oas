# Test Case: Operation Object Missing Responses

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where an Operation Object is missing the required `responses` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#operation-object):

> "This object MUST contain a field named `responses`."

This is a normative MUST requirement. The `responses` field is mandatory and must contain at least one response.

## Expected Behavior
The validator MUST:
1. Detect that the Operation Object `responses` field is missing
2. Emit an error with code `OAS30.OPERATION.RESPONSES_REQUIRED`
3. Report the location at the operation path (e.g., `#/paths/~1users/get`)
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- `paths` object with a `get` operation that has `operationId` but missing `responses`

This represents a malformed OpenAPI 3.0 document where an Operation Object is missing the required `responses` field.
