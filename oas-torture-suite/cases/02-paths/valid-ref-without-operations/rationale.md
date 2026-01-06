# Test Case Rationale

## Purpose
Verify that a Path Item Object can be a reference ($ref) without HTTP operations, which is valid per the OpenAPI 3.1 specification.

## Scenario
This test case creates two paths:
1. `/api` - Uses `$ref` to reference a path item component (valid - no operations alongside)
2. `/users` - Has inline `get` operation (valid - no mixing of $ref with operations)

## Expected Behavior
- **Outcome**: PASS
- **Why**: Path Item Objects may use `$ref` alone OR have HTTP operations, but NOT both simultaneously

## Related Rules
- Rule ID: OAS31.PATHS.RESERVED_OPERATION_NAME
- Spec reference: https://spec.openapis.org/oas/v3.1.0.html#path-item-object
