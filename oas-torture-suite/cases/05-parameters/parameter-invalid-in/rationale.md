# Test Case Rationale

## Purpose
Verify that Parameter Objects with invalid `in` values are rejected.

## Scenario
This test case defines an OpenAPI 3.1 document with a GET operation at `/users` that contains a parameter object. The parameter has an `in` value of `"invalid_location"`, which is not one of the allowed values specified in the OpenAPI 3.1 specification.

The parameter is defined with:
- `name`: "limit"
- `in`: "invalid_location" (INVALID - not one of: query, header, path, cookie)
- `schema`: integer type

## Expected Behavior
- **Outcome**: FAIL
- **Why**: The OpenAPI 3.1 specification (section 4.8.11 - Parameter Object) states that the `in` field is REQUIRED and MUST be one of: "query", "header", "path", or "cookie". The value "invalid_location" does not match any of these allowed values.

## Related Rules
- Rule ID: OAS31.PARAMETER.INVALID_IN_VALUE
- Spec reference: https://spec.openapis.org/oas/v3.1.0.html#parameter-object
