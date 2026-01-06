# Valid Request Body With Content

## Purpose
Validates that request bodies with content fields are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Request Body Object:
> The content field is REQUIRED and maps media types to schemas.

## Test Case
This test case provides an OAS 3.0 document with a request body that contains a valid content field with two media types (application/json and application/xml).

## Expected Behavior
Validators MUST accept this document without reporting OAS30.REQUESTBODY.CONTENT_REQUIRED errors.

## Related Test Cases
- `oas30-reqbody-missing-content` (FAIL): Tests missing content field
