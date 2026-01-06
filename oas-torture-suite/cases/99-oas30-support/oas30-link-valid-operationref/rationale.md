# Valid Link With operationRef

## Purpose
Validates that Link Objects with operationRef fields are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Link Object:
> Link Objects MUST contain either operationRef or operationId.

## Test Case
This test case provides an OAS 3.0 document with a Link Object containing a valid operationRef field using JSON Pointer syntax.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.LINK.MISSING_OPERATION_REF errors.

## Related Test Cases
- FAIL case would test missing both operationRef and operationId
