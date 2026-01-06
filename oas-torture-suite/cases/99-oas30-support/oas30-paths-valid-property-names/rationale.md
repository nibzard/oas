# Valid Path Item Property Names

## Purpose
Validates that Path Item Objects can use valid property names including HTTP methods and extensions.

## Specification Reference
OpenAPI 3.0 Specification Section Path Item Object:
> Path Item Objects can have properties for HTTP methods and other fields like summary, description, servers, parameters.

## Test Case
This test case provides an OAS 3.0 document with a Path Item Object containing all valid HTTP method names (get, post, put, delete, patch, options, head, trace) plus standard fields (summary, description, servers, parameters).

## Expected Behavior
Validators MUST accept this document without reporting OAS30.PATHS.RESERVED_OPERATION_NAME errors.

## Related Test Cases
- `oas30-paths-reserved-name` (FAIL): Tests reserved $ref as property name
