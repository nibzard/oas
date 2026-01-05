# Parameter Object Missing Required `in` Field

## Purpose
Validates that the Parameter Object `in` field is REQUIRED.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.11 (Parameter Object):
> The `in` field is REQUIRED and specifies the location of the parameter.

## Test Case
This test case provides an OAS document with a path containing a GET operation that has a parameter object missing the required `in` field. The parameter includes `name`, `description`, and `schema` fields but lacks the required `in` location specifier.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.PARAMETER.MISSING_IN` when a Parameter Object does not contain the required `in` field. The error should point to the parameter location (e.g., `#/paths/~1users/get/parameters/0`).

## Related Test Cases
- `valid-query-parameter` (PASS): Contains a valid query parameter with in: query
- `valid-path-parameter` (PASS): Contains a valid path parameter with in: path
- `parameter-invalid-in` (FAIL): Contains a parameter with invalid value for `in`
