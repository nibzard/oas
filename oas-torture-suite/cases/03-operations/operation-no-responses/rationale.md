# Operation Without Required `responses` Field

## Purpose
Validates that the Operation Object `responses` field is REQUIRED.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.10 (Operation Object):
> The `responses` field is REQUIRED and MUST contain at least one response.

## Test Case
This test case provides an OAS document with a path containing a GET operation that is missing the required `responses` field. The operation includes a `summary` field but lacks any response definitions.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.OPERATION.RESPONSES_REQUIRED` when an Operation Object does not contain the required `responses` field. The error should point to the operation location (e.g., `#/paths/~1users/get`).

## Related Test Cases
- `valid-one-path` (PASS): Contains operation with valid responses
- `operation-valid-responses` (PASS): Tests minimal valid responses
