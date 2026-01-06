# Unique Parameters by (name, location)

## Purpose
Validates that parameter combinations of (name, in) are unique within an operation.

## Specification Reference
OpenAPI 3.0 Specification Section Operation Object:
> Parameter Objects must have unique combinations of name and location.

## Test Case
This test case provides an OAS 3.0 document with three parameters: one path parameter (id) and two query parameters (include, fields). All (name, in) combinations are unique.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.OPERATION.DUPLICATE_PARAMETERS errors.

## Related Test Cases
- `oas30-operation-duplicate-params` (FAIL): Tests duplicate (name, in) combinations
