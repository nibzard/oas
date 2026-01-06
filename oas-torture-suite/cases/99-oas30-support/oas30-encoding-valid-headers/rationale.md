# Valid Encoding Headers

## Purpose
Validates that Encoding Objects can contain valid header definitions.

## Specification Reference
OpenAPI 3.0 Specification Section Encoding Object:
> Encoding headers must be valid Header Objects or references.

## Test Case
This test case provides an OAS 3.0 document with an Encoding Object containing headers both defined inline and via $ref to component headers.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.ENCODING.VALID_HEADERS errors.

## Related Test Cases
- FAIL case would test invalid header structures
