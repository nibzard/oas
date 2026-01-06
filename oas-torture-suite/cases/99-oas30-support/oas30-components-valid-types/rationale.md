# Valid Component Types

## Purpose
Validates that component subsections are properly typed as objects.

## Specification Reference
OpenAPI 3.0 Specification Section Components Object:
> Components subsections (schemas, parameters, responses, etc.) MUST be objects.

## Test Case
This test case provides an OAS 3.0 document with all component subsections properly typed as objects/maps.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.COMPONENTS.INVALID_TYPE errors.

## Related Test Cases
- `oas30-components-invalid-type` (FAIL): Tests components with non-object types
