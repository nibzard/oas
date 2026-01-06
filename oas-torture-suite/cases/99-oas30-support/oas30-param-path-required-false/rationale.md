# Test Case: Path Parameter With Required=False

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a path parameter has `required: false`.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#parameter-object):

> "For path parameters, the `required` field MUST be true."

This is a normative MUST requirement. Path parameters are always required by definition.

## Expected Behavior
The validator MUST:
1. Detect that a path parameter has `required: false`
2. Emit an error with code `OAS30.PARAMETER.PATH_REQUIRED_MUST_BE_TRUE`
3. Report the location of the parameter
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A path parameter with `required: false` (invalid)

This represents a malformed OpenAPI 3.0 document where a path parameter incorrectly has `required: false`.
