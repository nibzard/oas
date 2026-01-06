# Test Case: Reference Object Missing $ref (Edge Case)

## Purpose
Tests a schema that is a regular Schema Object, not a Reference Object. This should PASS because not every schema needs to be a reference.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#reference-object):

> "This object cannot contain additional properties..."

In OAS 3.0, a Reference Object is identified by the presence of a `$ref` field. If `$ref` is present, it MUST be the only field. If `$ref` is not present, the object is not a Reference Object and is treated as a regular object (like a Schema Object).

## Expected Behavior
The validator MUST:
1. Accept schemas without `$ref` as regular Schema Objects
2. Return a PASS outcome
3. Not emit any errors

Note: The `OAS30.REF.MISSING_REF_FIELD` rule would only apply if the validator determines the object is attempting to be a Reference Object but is missing the `$ref` field. In practice, this is difficult to detect unambiguously in OAS 3.0.

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A schema object with `description` but no `$ref` (valid Schema Object)

This represents a valid OpenAPI 3.0 document with an inline Schema Object (not a reference).
