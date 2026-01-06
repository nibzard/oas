# Test Case Rationale

## Purpose
Verify that nested $ref references are properly resolved and invalid references are detected.

## Scenario
This test case creates a complex nested reference structure where a request body references a schema, which references another schema, and the response contains an invalid reference to a specific property. This tests deep reference resolution capabilities.

## Expected Behavior
- **Outcome**: FAIL
- **Why**: The reference '#/components/schemas/UserBase/properties/name' is invalid because JSON pointers cannot reference individual properties directly within a schema

## Related Rules
- Rule ID: OAS31.REF.LOCAL_NOT_FOUND
- Spec reference: https://spec.openapis.org/oas/v3.1.0.html#reference-object