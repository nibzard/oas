# Reference Object with Illegal Sibling Fields

## Purpose
Validates that a Reference Object with properties other than `$ref`, `summary`, or `description` is rejected as invalid. This tests the negative case for the Reference Object's structural restrictions.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.23 (Reference Object):

> This object cannot be extended with additional properties and any properties added SHALL be ignored.

The spec explicitly lists only these fixed fields for Reference Objects:
- `$ref` (REQUIRED)
- `summary` (optional)
- `description` (optional)

## Test Case
This test case provides an OAS document with a Reference Object that contains an **illegal** sibling property `type` alongside `$ref`:

```yaml
schema:
  $ref: '#/components/schemas/User'
  type: object  # ILLEGAL
```

The `type` field is not permitted in a Reference Object. Only `summary` and `description` may appear alongside `$ref`.

## Expected Behavior
Validators MUST reject this document with outcome FAIL. The validation error should indicate that the Reference Object contains an illegal sibling field.

## Notes
- In OpenAPI 3.1, Reference Objects are intentionally restrictive
- Only `summary` and `description` are allowed as siblings to `$ref`
- Other properties like `type`, `properties`, `required`, etc. are forbidden
- The "SHALL be ignored" language in the spec means tooling should ignore such properties, but they represent malformed input
- A Reference Object must either be pure (only `$ref`, plus optional `summary`/`description`) or not be a Reference Object at all
- This differs from Schema Objects in OpenAPI 3.1, which CAN have `$ref` with siblings (due to JSON Schema 2020-12)

## Related Test Cases
- `valid-ref-only` (PASS): Tests Reference Object with only $ref field
- `ref-missing-dollar-ref` (FAIL): Tests Reference Object missing required $ref field
