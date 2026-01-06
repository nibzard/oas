# Test Case: Reference Object With Sibling Properties

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a Reference Object has sibling properties besides `$ref`.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#reference-object):

> "This object cannot contain additional properties and any additional properties MUST be ignored..."

In OAS 3.0, a Reference Object MUST NOT contain any properties other than `$ref`. This is different from OAS 3.1 which allows certain sibling properties.

## Expected Behavior
The validator MUST:
1. Detect that a Reference Object has sibling properties
2. Emit an error with code `OAS30.REF.SIBLING_NOT_ALLOWED`
3. Report the location of the reference
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A Reference Object with both `$ref` and `type` (invalid in OAS 3.0)

This represents a malformed OpenAPI 3.0 document where a Reference Object has sibling properties.
