# Valid Tag With External Docs

## Purpose
Validates that Tag Objects can contain valid externalDocs fields.

## Specification Reference
OpenAPI 3.0 Specification Section Tag Object:
> Tag Objects may optionally contain externalDocs following External Documentation Object structure.

## Test Case
This test case provides an OAS 3.0 document with Tag Objects containing externalDocs with proper url and description fields.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.TAG.VALID_EXTERNALDOCS errors.

## Related Test Cases
- FAIL case would test invalid externalDocs structure
