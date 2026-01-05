# Valid Request Body with Content - PASS Test

## Purpose
Validates that a properly configured Request Body Object with a `content` field containing media type and schema passes validation. This test verifies the validator correctly recognizes a complete, spec-compliant Request Body Object.

## Specification Reference
OpenAPI Specification 3.1.0, Section 4.8.13 - Request Body Object:

> The Request Body Object **MUST** contain either a `content` field or a (deprecated) `schema` field.

The `content` field is a map of media type identifiers to Media Type Objects. Each Media Type Object MAY contain a `schema` field describing the structure of the request body for that media type.

## Test Case Description
This test provides a minimal OAS 3.1 document with:
- A path `/users` with a POST operation
- A `requestBody` object that includes:
  - A `description` field (optional but present for documentation)
  - A `content` map with key `application/json`
  - A Media Type Object with a `schema` defining the request body structure
  - The schema defines an object with `name` and `email` properties, both required

The Request Body Object is complete and properly configured according to OAS 3.1 requirements.

## Expected Behavior
The validator MUST:
1. Recognize the Request Body Object has the required `content` field
2. Validate the content map contains at least one media type
3. Validate the Media Type Object schema is properly structured
4. Report a PASS outcome with no errors

## Why This Passes
This test case demonstrates a fully compliant Request Body Object:
- The `content` field is present (required)
- A valid media type (`application/json`) is specified
- The schema describes the request body structure using JSON Schema Draft 2020-12
- The operation uses POST method, which appropriately allows a request body
- All required fields at each level are present and valid

This is the "happy path" for Request Body Objects, showing the expected usage pattern for API operations that accept request bodies.
