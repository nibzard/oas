# Valid Path Parameter

## Purpose
Validates that a properly configured path parameter (in: path, required: true) passes validation.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.11 (Parameter Object):
> If the parameter location is "path", this property [required] is REQUIRED and its value MUST be true.

## Test Case
This test case provides an OAS document with a path `/users/{userId}` containing a GET operation that has a path parameter (in: path) with required explicitly set to true. This is the minimal valid configuration for a path parameter and should pass all validation rules.

## Expected Behavior
Validators MUST NOT report any errors for this document. The path parameter is correctly configured with:
- name: userId (required field)
- in: path (required field, valid value)
- required: true (required for path parameters, and set to the mandatory value true)
- schema: type: string (valid Schema Object)

This is the positive test case corresponding to `path-param-required-false` (FAIL), demonstrating that a properly configured path parameter validates successfully.

## Related Test Cases
- `path-param-required-false` (FAIL): Path parameter with required=false violates the spec
