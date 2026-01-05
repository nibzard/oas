# Path Parameter With required=false

## Purpose
Validates that path parameters MUST have required=true.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.11 (Parameter Object):
> If the parameter location is "path", this property [required] is REQUIRED and its value MUST be true.

## Test Case
This test case provides an OAS document with a path `/users/{userId}` containing a GET operation that has a path parameter (in: path) with required explicitly set to false. This violates the requirement that all path parameters must have required=true.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.PARAMETER.PATH_REQUIRED_MUST_BE_TRUE` when a Parameter Object has in: path and required is set to false (or omitted, as it defaults to false). The error should point to the parameter location (e.g., `#/paths/~1users~1{userId}/get/parameters/0`).

## Related Test Cases
- `valid-path-parameter` (PASS): Contains a valid path parameter with required=true
- `parameter-missing-required` (FAIL): Path parameter missing required field entirely
