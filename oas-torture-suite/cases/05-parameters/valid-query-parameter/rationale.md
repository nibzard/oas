# Valid Query Parameter

## Purpose
Validates that a Parameter Object with `in: query` and all required fields passes validation.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.11 (Parameter Object) defines:
- `name` (REQUIRED): The name of the parameter.
- `in` (REQUIRED): The location of the parameter. Possible values are "query", "header", "path", or "cookie".
- `description` (OPTIONAL): A description of the parameter.
- `schema` or `content` (REQUIRED at least one): The schema defining the type used for the parameter.
- `required` (OPTIONAL, default=false): Whether this parameter is mandatory.

For query parameters:
- `in` must be set to "query"
- `required` defaults to false (optional query parameter)

## Test Case
This test case provides a valid query parameter with:
- `name`: "limit"
- `in`: "query" (valid location value)
- `description`: A clear description of the parameter
- `schema`: Defines the parameter as an integer with validation constraints
- `required`: Not specified (defaults to false, appropriate for query parameters)

## Expected Behavior
Validators MUST accept this document as valid with no errors.

## Related Test Cases
- `parameter-missing-name` (FAIL): Tests Parameter missing required `name` field
- `parameter-missing-in` (FAIL): Tests Parameter missing required `in` field
- `parameter-invalid-in` (FAIL): Tests Parameter with invalid `in` value
- `valid-path-parameter` (PASS): Tests a valid path parameter (with `required: true`)
