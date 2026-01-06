# Test Case: Paths Field Invalid Type

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where the `paths` field is not an object.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#paths-object):

> "It is an object..." and "The name of the property MUST be a..."

The `paths` field MUST be of type object, not a string, array, or other type.

## Expected Behavior
The validator MUST:
1. Detect that the `paths` field is not an object
2. Emit an error with code `OAS30.PATHS.INVALID_TYPE`
3. Report the location at `#/paths`
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- `paths` field set to a string value (invalid)

This represents a malformed OpenAPI 3.0 document where the `paths` field has an invalid type.
