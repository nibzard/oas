# RequestBody with Valid Content

## Purpose
Validates that a RequestBody Object with the required `content` field passes validation.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.13 (Request Body Object) defines:
- `description` (OPTIONAL): A description of the request body.
- `content` (REQUIRED): The content of the request body. The key is a media type or media type range and the value describes it.
- `required` (OPTIONAL, default=false): Determines whether the request body is required in the request.

Section 4.8.9 (Operation Object) specifies:
- RequestBody SHALL NOT be used with GET, HEAD, or DELETE methods.

## Test Case
This test case provides a valid RequestBody Object for a POST operation with:
- `description`: A clear description of the request body
- `content`: Contains the media type `application/json` with a schema defining the request body structure
  - The schema defines an object with `name` and `email` properties
  - Both properties are marked as required
- Used with POST method (valid - requestBody not allowed with GET/HEAD/DELETE)

## Expected Behavior
Validators MUST accept this document as valid with no errors.

## Related Test Cases
- `requestbody-no-content` (FAIL): Tests RequestBody missing required `content` field
- `requestbody-with-get` (FAIL): Tests requestBody used with GET method (not allowed)
