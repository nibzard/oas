# Valid Media Type Schema

## Purpose
Validates that media type schema fields contain valid Schema Objects.

## Specification Reference
OpenAPI 3.0 Specification Section Media Type Object:
> If present, the schema field must contain a valid Schema Object.

## Test Case
This test case provides an OAS 3.0 document with valid schema definitions in media type objects, including inline schemas and references.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.MEDIA_TYPE.INVALID_SCHEMA_TYPE errors.
