# Test Case: Parameter Object Invalid In Value

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a Parameter Object has an invalid `in` value.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#parameter-object):

> "The value of this field MUST be one of: \"query\", \"header\", \"path\", or \"cookie\"."

This is a normative MUST requirement. The `in` field must be one of the four allowed values.

## Expected Behavior
The validator MUST:
1. Detect that a Parameter Object `in` field has an invalid value
2. Emit an error with code `OAS30.PARAMETER.INVALID_IN_VALUE`
3. Report the location of the parameter's `in` field
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A parameter with `in: invalid_location` (not a valid value)

This represents a malformed OpenAPI 3.0 document where a Parameter Object has an invalid `in` value.
