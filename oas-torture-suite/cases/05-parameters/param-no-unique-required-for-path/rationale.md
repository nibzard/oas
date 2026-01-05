# Path Parameter with Required=True

## Purpose
Validates a path parameter with required=true, which is the correct configuration.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.12 (Parameter Object):
> For `in: path`, the `required` field is REQUIRED and MUST be true.

## Test Case
This test case provides an OAS document with a path parameter that correctly has `required: true`. This validates the positive case where the parameter follows the specification.

## Expected Behavior
Validators MUST report PASS outcome. The path parameter has required=true as required by the spec.

## Related Test Cases
- `path-param-required-false` (FAIL): Tests path parameter with required=false
- `valid-path-param` (PASS): Tests another valid path parameter example
