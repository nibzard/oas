# Valid Response Object with Content and Schema

## Purpose
Validates that a Response Object with both required `description` and `content` fields, where `content` contains a media type with a valid Schema Object, passes validation.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.12 (Response Object):
> The `description` field is REQUIRED.
> The `content` field is a map of Media Type Objects.

OpenAPI 3.1 Specification Section 4.8.13 (Media Type Object):
> The `schema` field contains the schema defining the type used for the request body or response content.

## Test Case
This test case provides an OAS document with a path containing a GET operation that has a properly configured Response Object at status code `200`. The response includes:
- The required `description` field
- A `content` field with `application/json` media type
- A valid Schema Object defining an array of user objects with `id` (integer) and `name` (string) properties

## Expected Behavior
Validators MUST accept this Response Object as valid and report a PASS outcome. The response contains all required fields and the schema within the media type object is a valid Schema Object following JSON Schema Draft 2020-12.

## Related Test Cases
- `response-no-description` (FAIL): Tests Response Object missing required `description` field
- `valid-one-path` (PASS): Contains minimal valid response with description
