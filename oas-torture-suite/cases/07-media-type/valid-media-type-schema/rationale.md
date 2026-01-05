# Valid Media Type with Schema

## Purpose
Validates a properly defined media type object with a valid schema.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.9 (Media Type Object):
> The `schema` property, if present, MUST be a valid Schema Object.

## Test Case
This test case provides an OAS document with a media type object containing a valid JSON Schema Draft 2020-12 schema object with type, required, and properties.

## Expected Behavior
Validators MUST report PASS outcome. The schema is a valid Schema Object.

## Related Test Cases
- `media-type-invalid-schema` (FAIL): Tests invalid schema in media type
