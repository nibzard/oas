# Content Not Object - FAIL Test

## Purpose
Validates that the `content` field in RequestBody and Response Objects MUST be an object/map that maps media type patterns to Media Type Objects. This test verifies the validator correctly identifies when the `content` field contains an invalid type (e.g., a plain string instead of an object).

## Specification Reference
OpenAPI Specification 3.1.0, Section 4.8.13 - Request Body Object:

> A map containing the representations for the parameter. The key is the media type and the value describes it. The map MUST contain at least one entry.

OpenAPI Specification 3.1.0, Section 4.8.12 - Response Object:

> A map containing the representations for the response. The key is the media type and the value describes it.

For both Request Body and Response Objects, the `content` field is defined as a **map** (object), not a string, array, or other type.

## Test Case Description
This test provides a minimal OAS 3.1 document with:
- A path `/users` with a POST operation
- A `requestBody` object with a `content` field
- **Invalid** content value: a plain string `"this should be an object, not a string"` instead of a map/object

The `content` field exists but is not a valid object/map structure.

## Expected Behavior
The validator MUST:
1. Detect that the `content` field at `/paths/~1users/post/requestBody/content` is not an object
2. Report a FAIL outcome
3. Return error with code `OAS31.MEDIA_TYPE.CONTENT_INVALID_TYPE`
4. Indicate ERROR severity (this is a structural requirement violation)

## Why This Is a Failure
The `content` field in Request Body and Response Objects MUST be a map/object where:
- Keys are media type patterns (e.g., `application/json`, `text/plain`, `*/*`)
- Values are Media Type Objects (which may contain `schema`, `encoding`, `examples` fields)

A plain string value:
- Cannot map media type patterns to their representations
- Violates the structural contract defined by the OpenAPI Specification
- Makes it impossible for tools to determine what media types are accepted or returned
- Breaks the fundamental request/response content negotiation mechanism

Valid `content` values:
```yaml
content:
  application/json:
    schema:
      type: object
  text/plain:
    schema:
      type: string
```

Invalid `content` values:
- String: `"content"`
- Array: `["application/json"]`
- Number: `123`
- Boolean: `true`
- Null: `null`
