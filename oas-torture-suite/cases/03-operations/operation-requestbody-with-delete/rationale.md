# Request Body with DELETE Method

## Purpose
Tests that a DELETE operation with requestBody is structurally valid (though discouraged).

## Specification Reference
OpenAPI 3.1 Specification Section 4.7.13 (Operation Object):
> An operation with a requestBody SHOULD NOT have a GET, HEAD, or DELETE method.

Note: This is a SHOULD NOT (advisory), not a MUST (requirement). The spec explicitly allows it but discourages the practice.

## Test Case
This test case provides an OAS document with a DELETE operation that includes a requestBody. While not recommended, this is structurally valid.

## Expected Behavior
Validators MUST report PASS outcome (or at most a WARNING). Since the spec says "SHOULD NOT" not "MUST NOT", this is not an error.

## Related Test Cases
- `requestbody-with-get` (FAIL/ADVISORY): Tests GET with requestBody (more strongly discouraged)
- `valid-requestbody` (PASS): Tests proper requestBody usage with POST/PUT
