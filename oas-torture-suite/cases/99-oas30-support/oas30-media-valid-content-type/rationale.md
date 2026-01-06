# Valid Media Type Content Object

## Purpose
Validates that media type content fields are proper objects/maps.

## Specification Reference
OpenAPI 3.0 Specification Section Media Type Object:
> The content field MUST be a map from media type to Media Type Objects.

## Test Case
This test case provides an OAS 3.0 document with properly structured content fields in both request bodies and responses.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.MEDIA_TYPE.CONTENT_INVALID_TYPE errors.

## Related Test Cases
- `oas30-media-content-invalid-type` (FAIL): Tests content as non-object type
