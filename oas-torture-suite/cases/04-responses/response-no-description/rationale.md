# Response Object Without Required `description` Field

## Purpose
Validates that the Response Object `description` field is REQUIRED.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.12 (Response Object):
> The `description` field is REQUIRED.

## Test Case
This test case provides an OAS document with a path containing a GET operation that has a response defined at status code `200`, but the Response Object is missing the required `description` field. The response does include a `content` field with a valid schema.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.RESPONSE.MISSING_DESCRIPTION` when a Response Object does not contain the required `description` field. The error should point to the specific response location (e.g., `#/paths/~1users/get/responses/200`).

## Related Test Cases
- `valid-one-path` (PASS): Contains response with description
- `response-with-description` (PASS): Tests minimal valid response with description
