# Test Case: Media Type Content Field Invalid Type

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where the `content` field in a RequestBody or Response Object is not an object/map.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#media-type-object):

> "The `content` field is a map..."

The `content` field MUST be an object/map mapping media types to Media Type Objects, not a string, array, or other type.

## Expected Behavior
The validator MUST:
1. Detect that the `content` field has an invalid type
2. Emit an error with code `OAS30.MEDIA_TYPE.CONTENT_INVALID_TYPE`
3. Report the location of the `content` field
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A request body with `content` set to a string (invalid)

This represents a malformed OpenAPI 3.0 document where the `content` field has an invalid type.
