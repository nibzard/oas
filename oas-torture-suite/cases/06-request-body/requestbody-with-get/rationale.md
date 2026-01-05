# Request Body With GET Method - FAIL Test

## Purpose
Validates that a Request Body Object SHOULD NOT be used with GET, HEAD, or DELETE HTTP methods. This test verifies the validator correctly identifies when a requestBody is present on an operation using one of these methods.

## Specification Reference
OpenAPI Specification 3.1.0, Section 4.8.9 - Operation Object:

> The `requestBody` is **SHALL NOT** be used with HTTP methods that do not define a message body (e.g., GET, HEAD, DELETE).

The spec explicitly states that certain HTTP methods which semantically do not carry a message body SHOULD NOT have a `requestBody` defined in the OpenAPI description.

## Test Case Description
This test provides a minimal OAS 3.1 document with:
- A path `/users` with a **GET** operation
- A `requestBody` object defined with valid content structure
- The operation is otherwise valid (has responses, etc.)

The Request Body Object is syntactically correct, but its presence on a GET method violates the spec's "SHOULD NOT" requirement.

## Expected Behavior
The validator MUST:
1. Detect that the GET operation at `/paths/~1users/get` contains a `requestBody` field
2. Report a FAIL outcome
3. Return error with code `OAS31.OPERATION.REQUEST_BODY_WITH_GET_METHOD`
4. Indicate WARNING severity (this is a "SHOULD NOT" level requirement, not a "MUST NOT")

## Why This Is a Failure
Per HTTP semantics (RFC 7231, RFC 9110):
- **GET** requests are defined to retrieve data and have no message body
- **HEAD** is like GET but only retrieves headers (no body)
- **DELETE** requests remove a resource and typically have no body

While technically some implementations MAY accept a body on these methods, the OpenAPI spec explicitly discourages this pattern as it:
- Violates HTTP method semantics
- Creates interoperability problems
- Confuses API consumers
- May be rejected by some servers/proxies

The same rule applies to HEAD and DELETE methods, which are checked by the same rule.

## Related Tests
- PASS: POST/PUT/PATCH with requestBody (expected and valid)
- FAIL: HEAD with requestBody (same rule, different method)
- FAIL: DELETE with requestBody (same rule, different method)
