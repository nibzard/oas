# Test Case: Tag Object Missing Name

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a Tag Object is missing the required `name` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#tag-object):

> "A Tag object MUST contain a field named `name`."

This is a normative MUST requirement. The `name` field is mandatory.

## Expected Behavior
The validator MUST:
1. Detect that a Tag Object `name` field is missing
2. Emit an error with code `OAS30.TAG.MISSING_NAME`
3. Report the location of the tag
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A tag with `description` but missing `name`

This represents a malformed OpenAPI 3.0 document where a Tag Object is missing the required `name` field.
