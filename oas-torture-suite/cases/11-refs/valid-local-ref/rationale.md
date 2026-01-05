# Valid Local $ref

## Purpose
Validates that a properly configured local $ref correctly references a schema defined in components/schemas.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.20 (Reference Object):
> This object cannot contain additional properties and the properties it does contain MUST follow the described format. A Reference Object is simple: it has a single property `$ref` - a string URI reference to the location of the JSON being referenced.

OpenAPI 3.1 Specification Section 4.8.21 (Reference Object Examples):
> ```json
> {
>   "$ref": "#/components/schemas/Person"
> }
> ```

## Test Case
This test case provides an OAS document with a valid local $ref that correctly references a schema defined in `components/schemas/User`. The reference uses a JSON Pointer fragment identifier (`#/components/schemas/User`) to point to the target schema within the same document.

The document structure:
- Path `/users` with a GET operation
- Response schema uses `$ref: '#/components/schemas/User'`
- The target schema `User` is properly defined in `components/schemas`

## Expected Behavior
Validators MUST accept this document as valid with outcome PASS. The local $ref must successfully resolve to the referenced schema node, and the document must pass all validation checks.

## Notes
- Local references use JSON Pointer (RFC 6901) fragment identifiers
- The `~1` character sequence encodes `/` in JSON Pointer paths
- The `~0` character sequence encodes `~` in JSON Pointer paths
- Reference Objects in OAS 3.1 cannot contain additional properties alongside `$ref`
- This test validates the positive case: a correctly structured and resolvable local $ref

## Related Test Cases
- `ref-missing-dollar-ref` (FAIL): Tests Reference Object missing required $ref field
- `ref-local-not-found` (FAIL): Tests $ref pointing to non-existent target
- `ref-cycle-detected` (FAIL): Tests $ref cycle detection
