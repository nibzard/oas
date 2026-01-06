# Test Case: Duplicate Operation Parameters

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where an operation has duplicate parameters (same `name` and `in` location).

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#operation-object):

> "For each parameter, the `name` and `in` values MUST be unique."

This is a normative MUST requirement. Parameter uniqueness is determined by the combination of `name` and `in` fields.

## Expected Behavior
The validator MUST:
1. Detect that an operation has duplicate parameters (same name and location)
2. Emit an error with code `OAS30.OPERATION.DUPLICATE_PARAMETERS`
3. Report the location of one of the duplicate parameters
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- An operation with two parameters having the same `name: limit` and `in: query`

This represents a malformed OpenAPI 3.0 document where an operation has duplicate parameters.
