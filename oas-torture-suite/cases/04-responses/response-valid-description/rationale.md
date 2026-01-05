# Response with Valid Description

## Purpose
Validates that a Response Object with the required `description` field passes validation.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.12 (Response Object) defines:
- `description` (REQUIRED): A description of the response. [CommonMark syntax](https://spec.commonmark.org/) MAY be used for rich text representation.

## Test Case
This test case provides multiple valid Response Objects, each containing:
- The required `description` field
- A clear, human-readable description of the response

## Expected Behavior
Validators MUST accept this document as valid with no errors. Each response has the required `description` field.

## Related Test Cases
- `response-no-description` (FAIL): Tests Response missing required `description` field
