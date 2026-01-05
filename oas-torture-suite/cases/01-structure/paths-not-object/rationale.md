# Paths Field Invalid Type

## Purpose
Validates that the OpenAPI document root `paths` field MUST be an object (map from string to Path Item Object or reference).

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.1 (OpenAPI Object):
> The `paths` field is REQUIRED and must be a Paths Object.
>
> Section 4.8.2 (Paths Object):
> The value of the `paths` field MUST be an object, where each property name is a relative path to an individual endpoint, and the value is a Path Item Object or a reference.

## Test Case
This test case provides an OAS document where the `paths` field is set to a string value instead of an object. The document contains valid `openapi` and `info` fields, but the `paths` field has an invalid type (string).

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.PATHS.INVALID_TYPE` when the `paths` field is not an object type. The error should point to the `#/paths` JSON Pointer location.

## Related Test Cases
- `valid-minimal-document` (PASS): Contains valid `paths` object
- `missing-root-paths` (FAIL): Tests missing `paths` field
