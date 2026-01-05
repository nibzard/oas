# Test Case: Missing Root `openapi` Field

## Purpose
Validates that the OpenAPI validator correctly rejects a document that is missing the required root `openapi` version field.

## OpenAPI Specification Reference
According to the OpenAPI 3.1.0 specification (https://spec.openapis.org/oas/v3.1.0#openapi-object):

> "The OpenAPI object MUST contain a field named `openapi` which is a string."

This is a normative MUST requirement. The `openapi` field is mandatory and must specify the version of the OpenAPI Specification that the document conforms to.

## Expected Behavior
The validator MUST:
1. Detect that the root `openapi` field is missing
2. Emit an error with code `OAS31.STRUCT.MISSING_OPENAPI`
3. Report the location at the root of the document (`#/`)
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `info` object with title and version
- `paths` object (empty)
- Missing the required `openapi` version field

This represents a minimally malformed OpenAPI document where only the `openapi` field is absent.
