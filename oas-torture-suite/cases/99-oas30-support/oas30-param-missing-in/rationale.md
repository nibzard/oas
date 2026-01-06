# Test Case: Parameter Object Missing In

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a Parameter Object is missing the required `in` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#parameter-object):

> "A Parameter object MUST contain a field named `in`."

This is a normative MUST requirement. The `in` field is mandatory and specifies the location of the parameter.

## Expected Behavior
The validator MUST:
1. Detect that a Parameter Object `in` field is missing
2. Emit an error with code `OAS30.PARAMETER.MISSING_IN`
3. Report the location of the parameter
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A parameter with `name` but missing `in`

This represents a malformed OpenAPI 3.0 document where a Parameter Object is missing the required `in` field.
