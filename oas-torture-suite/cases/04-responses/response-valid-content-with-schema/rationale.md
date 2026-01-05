# Response Content with Schema Object

## Purpose
Validates that a Response Object with `content` containing a schema object passes validation.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.12 (Response Object) defines:
- `description` (REQUIRED): A description of the response.
- `content` (OPTIONAL): A map containing descriptions of potential response payloads. The key is a media type or media type range and the value describes it.
- `headers` (OPTIONAL): A maps of headers to include in the response.
- `links` (OPTIONAL): A map of operations links that can be followed from the response.

Section 3.1 (Media Type Object) defines:
- `schema` (OPTIONAL): The schema defining the type used for the request body.

## Test Case
This test case provides a valid Response Object with:
- `description`: "Successful response" (required field)
- `content`: Contains the media type `application/json` with a schema
  - The schema defines an array of user objects
  - Each user object has `id`, `name`, and `email` properties
  - The `id` and `name` properties are marked as required

## Expected Behavior
Validators MUST accept this document as valid with no errors.

## Related Test Cases
- `response-no-description` (FAIL): Tests Response missing required `description` field
- `response-valid-description` (PASS): Tests Response with description but no content
