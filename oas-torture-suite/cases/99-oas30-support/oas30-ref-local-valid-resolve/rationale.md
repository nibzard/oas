# Valid Local References

## Purpose
Validates that local $ref references with valid JSON Pointers are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Reference Object:
> Local references use JSON Pointer syntax (RFC 6901) and must resolve to existing nodes.

## Test Case
This test case provides an OAS 3.0 document with valid local references using JSON Pointer syntax (#/components/schemas/User and #/components/schemas/Error).

## Expected Behavior
Validators MUST accept this document without reporting OAS30.REF.LOCAL_NOT_FOUND errors.

## Related Test Cases
- `oas30-ref-local-not-found` (FAIL): Tests invalid local references
