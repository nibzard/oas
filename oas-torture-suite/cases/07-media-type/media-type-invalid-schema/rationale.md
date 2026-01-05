# Media Type Invalid Schema Type - FAIL Test

## Purpose
Validates that when a Media Type Object contains a `schema` field, it MUST be a valid Schema Object. This test verifies the validator correctly identifies when the `schema` field contains an invalid type (e.g., a plain string instead of an object).

## Specification Reference
OpenAPI Specification 3.1.0, Section 4.8.14 - Media Type Object:

> The schema defining the type used for the request body or response content, if the content is serialized via a specific media type. **MUST** be a Schema Object.

The Schema Object is defined in Section 4.8.23 and follows the JSON Schema Draft 2020-12 specification.

## Test Case Description
This test provides a minimal OAS 3.1 document with:
- A path `/users` with a POST operation
- A `requestBody` object with a `content` map
- A media type `application/json` with a `schema` field
- **Invalid** schema value: a plain string `"not a schema object"` instead of a Schema Object

The Media Type Object exists and contains a `schema` field, but the value is not a valid Schema Object.

## Expected Behavior
The validator MUST:
1. Detect that the `schema` field at `/paths/~1users/post/requestBody/content/application~1json/schema` is not a Schema Object
2. Report a FAIL outcome
3. Return error with code `OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE`
4. Indicate ERROR severity (this is a structural requirement violation)

## Why This Is a Failure
The `schema` field in a Media Type Object MUST be a Schema Object, which is a structured object following JSON Schema Draft 2020-12. A plain string value:
- Cannot describe the structure of request/response content
- Cannot provide type validation rules
- Violates the structural contract defined by the OpenAPI Specification
- Makes it impossible for tools to validate or generate code for this media type

Valid `schema` values include:
- An object with JSON Schema keywords (`type`, `properties`, `required`, etc.)
- A boolean (`true` for any schema, `false` for no schema)
- A Reference Object (`{"$ref": "#/components/schemas/..."}`)
