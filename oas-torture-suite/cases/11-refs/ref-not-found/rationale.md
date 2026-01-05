# Local $ref Not Found

## Purpose
Validates that validators correctly detect and report local $ref values that point to non-existent JSON Pointer locations within the document.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.20 (Reference Object):
> The $ref property is a string value representing a URI reference to the location of the JSON being referenced. The referenced JSON MUST be valid according to the specification for the target structure.

OpenAPI 3.1 Specification Section 4.8.21 (Reference Object Examples):
> Reference Objects use JSON Pointer (RFC 6901) fragment identifiers to reference locations within the same document.

## Test Case
This test case provides an OAS document with a local $ref that attempts to reference a schema (`#/components/schemas/User`) that does not exist in the components/schemas map. The components section contains a `Person` schema but not the referenced `User` schema.

The document structure:
- Path `/users` with a GET operation
- Response schema uses `$ref: '#/components/schemas/User'`
- The target schema `User` is NOT defined in `components/schemas`
- Only `Person` schema exists (demonstrating the mismatch)

## Expected Behavior
Validators MUST reject this document with outcome FAIL. The validator MUST detect that the local $ref cannot be resolved to an existing node and report an error with rule OAS31.REF.LOCAL_NOT_FOUND.

Error details:
- **rule_id**: OAS31.REF.LOCAL_NOT_FOUND
- **json_pointer**: Location of the $ref that failed resolution
- **message**: Clear indication of which reference failed and what was expected

## Notes
- Local references use JSON Pointer (RFC 6901) fragment identifiers
- JSON Pointer resolution is case-sensitive
- The referenced path must exist at the time of validation
- This is a structural error: the document is incomplete and cannot be properly interpreted
- Validators should not attempt to "guess" or suggest similar names
- The error should be reported at the location of the $ref, not at the missing target

## Related Test Cases
- `valid-local-ref` (PASS): Tests correctly structured and resolvable local $ref
- `ref-missing-dollar-ref` (FAIL): Tests Reference Object missing required $ref field
- `ref-cycle-detected` (FAIL): Tests $ref cycle detection
