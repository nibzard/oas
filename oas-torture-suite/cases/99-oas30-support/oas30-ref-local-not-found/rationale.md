# Test Case: Local $ref Not Found

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a local `$ref` JSON Pointer does not resolve to an existing node.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#reference-object):

> "$ref is a JSON Pointer..." and "The referenced definition must exist."

This is a normative MUST requirement. Local `$ref` values must resolve to valid locations within the document.

## Expected Behavior
The validator MUST:
1. Detect that a local `$ref` does not resolve
2. Emit an error with code `OAS30.REF.LOCAL_NOT_FOUND`
3. Report the location of the invalid reference
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A `$ref` pointing to `#/components/schemas/NonExistent` which does not exist

This represents a malformed OpenAPI 3.0 document where a local reference does not resolve.
