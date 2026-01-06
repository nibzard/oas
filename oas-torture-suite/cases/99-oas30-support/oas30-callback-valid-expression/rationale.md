# Valid Callback With Runtime Expression

## Purpose
Validates that Callback Objects can contain valid runtime expressions.

## Specification Reference
OpenAPI 3.0 Specification Section Callback Object:
> Callback expressions use runtime expression syntax like {$url#}.

## Test Case
This test case provides an OAS 3.0 document with a Callback Object containing a valid runtime expression {$url} that resolves to a Path Item Object.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.CALLBACK.VALID_EXPRESSION errors.

## Related Test Cases
- FAIL case would test invalid runtime expressions
