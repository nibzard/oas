# Test Case: Missing Root `paths` Field

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document that is missing the required root `paths` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#openapi-object):

> "The OpenAPI object MUST contain a field named `paths`."

This is a normative MUST requirement. The `paths` field is mandatory and must be a Paths Object.

## Expected Behavior
The validator MUST:
1. Detect that the root `paths` field is missing
2. Emit an error with code `OAS30.STRUCT.MISSING_PATHS`
3. Report the location at the root of the document (`#/`)
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- Missing the required `paths` field

This represents a minimally malformed OpenAPI 3.0 document where only the `paths` field is absent.
