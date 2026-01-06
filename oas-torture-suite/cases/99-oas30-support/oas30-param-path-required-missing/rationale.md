# Test Case: Path Parameter Missing Required Field

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a path parameter is missing the `required` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#parameter-object):

> "For path parameters, the `required` field MUST be true."

This is a normative MUST requirement. Path parameters must have `required: true` explicitly set.

## Expected Behavior
The validator MUST:
1. Detect that a path parameter is missing the `required` field
2. Emit an error with code `OAS30.PARAMETER.PATH_REQUIRED_MUST_BE_TRUE`
3. Report the location of the parameter
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A path parameter without the `required` field

This represents a malformed OpenAPI 3.0 document where a path parameter is missing the required `required` field.
