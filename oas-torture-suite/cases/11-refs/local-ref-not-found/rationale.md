# Local $ref Not Found

## Purpose
Validates that local $ref JSON Pointers must resolve to an existing node in the document.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.12 (Reference Object):
> Local $ref JSON Pointer must resolve to an existing node.

## Test Case
This test case provides an OpenAPI document with a schema reference to `#/components/schemas/User`, but the components.schemas object only contains a `Person` schema, not `User`. The $ref cannot be resolved and should produce an error.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.REF.LOCAL_NOT_FOUND` when a local $ref JSON Pointer does not resolve to an existing node in the document.

## Related Test Cases
- `valid-local-ref` (PASS): Valid local $ref that resolves correctly
- `valid-all-local-refs` (PASS): Multiple valid local refs
- `ref-not-found` (FAIL): Another test of unresolved ref
