# Parameter Object Missing Required `name` Field

## Purpose
Validates that the Parameter Object `name` field is REQUIRED.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.11 (Parameter Object):
> The `name` field is REQUIRED and represents the name of the parameter.

## Test Case
This test case provides an OAS document with a path containing a GET operation that has a parameter object missing the required `name` field. The parameter includes `in`, `description`, and `schema` fields but lacks the required `name` identifier.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.PARAMETER.MISSING_NAME` when a Parameter Object does not contain the required `name` field. The error should point to the parameter location (e.g., `#/paths/~1users/get/parameters/0`).

## Related Test Cases
- `valid-query-parameter` (PASS): Contains a valid query parameter with name
- `valid-path-parameter` (PASS): Contains a valid path parameter with name
