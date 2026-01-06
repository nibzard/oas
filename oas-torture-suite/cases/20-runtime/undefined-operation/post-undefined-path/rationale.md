# Undefined Operation - POST to GET-only Path

This test case validates detection of undefined operations. The spec defines
GET /users, but runtime traffic includes POST /users which is not defined.

**Invalid call:**
- POST /users (not defined in spec)

**Scenario:** FAIL - Operation not defined for this HTTP method
