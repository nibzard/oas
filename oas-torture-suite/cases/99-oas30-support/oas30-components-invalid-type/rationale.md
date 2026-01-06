# Test Case: Components Object Invalid Type

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a Components subsection has an invalid type.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#components-object):

> "Each object MUST be a map..." and components subsections are defined as objects.

Components subsections (schemas, parameters, responses, etc.) MUST be objects, not arrays, strings, or other types.

## Expected Behavior
The validator MUST:
1. Detect that a Components subsection has an invalid type
2. Emit an error with code `OAS30.COMPONENTS.INVALID_TYPE`
3. Report the location of the components subsection
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A components `schemas` field set to a string (invalid)

This represents a malformed OpenAPI 3.0 document where a Components subsection has an invalid type.
