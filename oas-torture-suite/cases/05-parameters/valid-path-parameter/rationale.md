# Valid Path Parameter

## Purpose
Validates that a Parameter Object with `in: path` and `required: true` passes validation.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.11 (Parameter Object) defines:
- `name` (REQUIRED): The name of the parameter.
- `in` (REQUIRED): The location of the parameter. Possible values are "query", "header", "path", or "cookie".
- `required` (REQUIRED for path parameters): Whether this parameter is mandatory.
- `description` (OPTIONAL): A description of the parameter.
- `schema` or `content` (REQUIRED at least one): The schema defining the type used for the parameter.

For path parameters specifically:
- `in` must be set to "path"
- `required` MUST be true (path parameters are always required)
- The parameter name MUST correspond to a path template placeholder enclosed in curly braces (e.g., `{userId}`)

## Test Case
This test case provides a valid path parameter with:
- `name`: "userId" (matches the path template `{userId}`)
- `in`: "path" (valid location value for path parameters)
- `required`: true (required for path parameters)
- `description`: A clear description of the parameter
- `schema`: Defines the parameter as a string
- Path template: `/users/{userId}` (contains the `{userId}` placeholder)

## Expected Behavior
Validators MUST accept this document as valid with no errors.

## Related Test Cases
- `parameter-missing-name` (FAIL): Tests Parameter missing required `name` field
- `parameter-missing-in` (FAIL): Tests Parameter missing required `in` field
- `parameter-invalid-in` (FAIL): Tests Parameter with invalid `in` value
- `path-param-required-false` (FAIL): Tests path parameter with `required: false` (invalid)
- `valid-query-parameter` (PASS): Tests a valid query parameter (with `required: false` or omitted)
