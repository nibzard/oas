# Valid Callback Expression Resolves to Path Item

## Purpose
Validates that Callback Object expressions resolve to valid Path Item Objects.

## Specification Reference
OpenAPI 3.0 Specification Section Callback Object:
> Callback expressions must resolve to a Path Item Object.

## Test Case
This test case provides an OAS 3.0 document with a Callback Object using a runtime expression $request.body#/callbackUrl that resolves to a valid Path Item Object with a POST operation.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.CALLBACK.MISSING_REF errors.

## Related Test Cases
- FAIL case would test expressions that don't resolve to Path Item Objects
