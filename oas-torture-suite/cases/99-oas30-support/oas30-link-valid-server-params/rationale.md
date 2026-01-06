# Valid Link With Server and Parameters

## Purpose
Validates that Link Objects can contain valid server and parameters references.

## Specification Reference
OpenAPI 3.0 Specification Section Link Object:
> Link Objects may contain server and parameters that reference valid definitions.

## Test Case
This test case provides an OAS 3.0 document with a Link Object containing a server object and runtime expressions for parameters and requestBody.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.LINK.VALID_SERVER_PARAMS errors.

## Related Test Cases
- FAIL case would test invalid server or parameter references
