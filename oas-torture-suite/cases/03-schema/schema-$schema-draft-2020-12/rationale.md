# Schema with Explicit $schema Declaration

## Purpose
Validates a schema object with an explicit $schema declaration matching the OAS 3.1 default.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.16 (Schema Object):
> Schemas can use the `$schema` keyword to explicitly declare the JSON Schema dialect.
> The default for OAS 3.1 is JSON Schema Draft 2020-12.

## Test Case
This test case provides an OAS document with a schema object that explicitly declares `$schema: https://json-schema.org/draft/2020-12/schema`, matching the OAS 3.1 default dialect.

## Expected Behavior
Validators MUST report PASS outcome. The explicit $schema declaration matches the expected default dialect for OAS 3.1.

## Related Test Cases
- `valid-schema-dialect` (PASS): Tests implicit default dialect
