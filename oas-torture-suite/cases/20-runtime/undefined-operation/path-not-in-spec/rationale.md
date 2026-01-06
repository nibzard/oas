# Undefined Operation - Path Not in Spec

This test case validates detection of calls to paths that don't exist in the
OpenAPI specification at all.

**Invalid call:**
- GET /products (path not defined in spec)

**Scenario:** FAIL - Path not found in specification
