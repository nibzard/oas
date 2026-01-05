# Duplicate Parameters (Same Name and Location)

## Purpose
Validates that operation parameter lists MUST NOT contain duplicate (name, location) combinations.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.11 (Parameter Object):
> A unique parameter is defined by a combination of a name and location.
> ... there can be only one "limit" query parameter and one "limit" path parameter.

OpenAPI 3.1 Specification Section 4.8.9 (Operation Object):
> "parameters" - A list of parameters that are applicable for this operation. ...

## Test Case
This test case provides an OAS document with a GET `/users` operation that contains two query parameters both named "limit". This violates the requirement that the combination of name and location must be unique within an operation's parameter list.

The duplicate parameters are:
- Parameter 0: name="limit", in="query"
- Parameter 1: name="limit", in="query"

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.OPERATION.DUPLICATE_PARAMETERS` when an Operation Object's parameter list contains duplicate (name, location) combinations. The error should point to the parameters array location (e.g., `#/paths/~1users/get/parameters`).

Note: Parameters with the same name but different locations (e.g., one "limit" in query and one "limit" in path) are NOT duplicates and are valid.

## Related Test Cases
- `valid-query-parameter` (PASS): Contains valid query parameters with unique names
- `valid-path-parameter` (PASS): Contains valid path parameters
- `same-name-different-location` (PASS): Same parameter name in different locations (query vs path) is valid
