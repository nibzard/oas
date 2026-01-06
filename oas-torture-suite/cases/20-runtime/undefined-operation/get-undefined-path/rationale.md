# Valid API - No Undefined Operations

This test case validates a well-defined API where all operations are properly
specified in the OpenAPI document. Runtime validation should not detect any
undefined operations when only defined paths are called.

**Valid calls:**
- GET /users (defined in spec)

**Scenario:** PASS - All operations are defined
