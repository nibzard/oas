# Valid Schema with Default Dialect

## Purpose
Validates a schema object using the default JSON Schema Draft 2020-12 dialect.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.16 (Schema Object):
> OAS 3.1 uses JSON Schema Draft 2020-12 as the default schema dialect.

## Test Case
This test case provides an OAS document with schema objects using standard JSON Schema Draft 2020-12 keywords: type, properties, required, minimum, minLength, format.

## Expected Behavior
Validators MUST report PASS outcome. All schema keywords are valid for JSON Schema Draft 2020-12.

## Related Test Cases
- `schema-$schema-draft-2020-12` (PASS): Tests explicit $schema declaration
- `media-type-invalid-schema` (FAIL): Tests invalid schema structure
