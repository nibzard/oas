# Reference Object Missing $ref Field

## Purpose
Validates that Reference Objects contain the required `$ref` field.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.20 (Reference Object):
> This object cannot contain additional properties and the properties it does contain MUST follow the described format. A Reference Object is simple: it has a single property `$ref` - a string URI reference to the location of the JSON being referenced.

## Test Case
This test case provides an OAS document with a media type schema that appears to be a reference-like structure (an object where a `$ref` is expected in certain contexts), but the `$ref` field is missing. Instead, the object contains schema properties directly (`type`, `properties`), which is invalid when a Reference Object is expected.

In this specific case, the media type schema field contains properties that would be valid for a Schema Object, but the structure is missing the required `$ref` field if it were intended to be a Reference Object.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.REF.MISSING_REF_FIELD` when a Reference Object is expected but the `$ref` field is missing.

## Notes
- The Reference Object is defined in OAS 3.1 §4.8.20 as having exactly one property: `$ref`
- When a Reference Object is used, it MUST contain the `$ref` field
- The `$ref` value MUST be a string containing a URI reference (RFC 3986)
- This test validates the structural requirement that Reference Objects contain `$ref`

## Related Test Cases
- `valid-local-ref` (PASS): Tests a valid local $ref into components
- `ref-local-not-found` (FAIL): Tests $ref pointing to non-existent target
- `ref-cycle-detected` (FAIL): Tests $ref cycle detection
