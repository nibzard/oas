# Test Case: Valid Info Object

## Purpose
Validates that the OpenAPI validator correctly accepts an OAS 3.0 document with a valid Info Object containing all required fields.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#info-object):

> "The Info object MAY contain other properties. All required fields are: `title`, `version`."

## Expected Behavior
The validator MUST:
1. Accept the document with a valid Info Object
2. Return a PASS outcome
3. Not emit any errors

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with `title` and `version` (all required fields)
- `paths` object with a valid operation

This represents a minimally valid OpenAPI 3.0 document with a complete Info Object.
