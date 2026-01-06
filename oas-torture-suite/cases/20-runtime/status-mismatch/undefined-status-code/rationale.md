# Undefined Status Code

This test case validates detection when the API returns a status code not
defined in the OpenAPI specification for that operation.

**Undefined status code:**
- 500 Internal Server Error (not defined in spec)

**Scenario:** FAIL - Status code not defined for this operation
