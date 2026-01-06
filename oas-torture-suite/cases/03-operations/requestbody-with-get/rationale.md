# Request Body with GET Method

## Purpose
Validates that operations SHOULD NOT have a requestBody with GET, HEAD, or DELETE methods.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.14 (Operation Object):
> Operation SHOULD NOT have requestBody with GET, HEAD, or DELETE methods.

Note: This is a SHOULD NOT requirement (not a MUST), so it's a warning rather than an error. Some APIs do use request bodies with GET methods, but it's generally discouraged.

## Test Case
This test case provides an OpenAPI document with a GET operation that includes a requestBody. While technically possible in some implementations, this is considered bad practice and discouraged by the specification.

## Expected Behavior
Validators SHOULD report a warning with rule ID `OAS31.OPERATION.REQUEST_BODY_WITH_GET_METHOD` when an operation with GET, HEAD, or DELETE method includes a requestBody. The level should be WARN (not ERROR) since this is a SHOULD NOT requirement.

## Related Test Cases
- `valid-operation` (PASS): Valid operation without requestBody
- `operation-requestbody-with-delete` (FAIL): Tests requestBody with DELETE method
- `requestbody-with-get` (FAIL): Tests requestBody with GET method in parameter context
