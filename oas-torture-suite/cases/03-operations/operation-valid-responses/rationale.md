# Operation with Valid Responses

## Purpose
Validates that an Operation Object with a minimal but valid `responses` field passes validation.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.9 (Operation Object) defines:
- `responses` (REQUIRED): A container for the expected responses of an operation.
- The container MUST contain at least one response code, and that code MUST be the default response or a successful response (in the 2xx or 3xx range).

Section 4.8.12 (Response Object) defines:
- `description` (REQUIRED): A description of the response.

## Test Case
This test case provides a GET operation with a valid `responses` field containing:
- HTTP status code `200` (a successful response in the 2xx range)
- A `description` field (required for Response Objects)

This represents the minimal valid configuration for an Operation Object's responses field.

## Expected Behavior
Validators MUST accept this document as valid with no errors.

## Related Test Cases
- `operation-no-responses` (FAIL): Tests Operation missing the required `responses` field
- `response-no-description` (FAIL): Tests Response missing required `description` field
