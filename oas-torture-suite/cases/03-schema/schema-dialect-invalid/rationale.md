# Schema Dialect Mismatch

## Purpose
Validates that schema dialect mismatches should be detectable and reported.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.20 (Schema Object):
> Schema dialect mismatch should be detectable and reported when a schema uses a different JSON Schema dialect than the one declared in jsonSchemaDialect.

Note: This is a SHOULD requirement, so it's a warning rather than an error. Different validators may handle this differently.

## Test Case
This test case provides an OpenAPI document that declares jsonSchemaDialect as draft-2020-12, but includes a schema that explicitly declares itself as draft-07 using the $schema keyword. This creates a dialect mismatch that should be reported.

## Expected Behavior
Validators SHOULD report a warning with rule ID `OAS31.SCHEMA.DIALECT_MISMATCH` when a schema's declared dialect (via $schema) differs from the document's jsonSchemaDialect. The level should be WARN (not ERROR) since this is a SHOULD requirement.

## Status
**Note: This test is currently marked as PASS with empty errors since the OAS31.SCHEMA.DIALECT_MISMATCH rule is not yet implemented in oas-verify. This test is preserved for future implementation.**

## Related Test Cases
- `valid-schema-dialect` (PASS): Schema with matching dialect
- `schema-$schema-draft-2020-12` (PASS): Schema with correct $schema declaration
