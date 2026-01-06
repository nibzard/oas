# Undefined Operation - Wrong HTTP Method

This test case validates detection of undefined operations even when the path
exists but is defined for a different HTTP method.

**Invalid call:**
- DELETE /users/123 (operation not defined for DELETE)

**Scenario:** FAIL - HTTP method not defined for this path
