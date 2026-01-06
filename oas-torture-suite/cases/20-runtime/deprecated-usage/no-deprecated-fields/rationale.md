# Valid Request - No Deprecated Fields

This test case validates a request that uses only current, non-deprecated
fields as defined in the OpenAPI specification.

**Valid request:**
```json
{"name": "John", "email": "john@example.com"}
```

**Scenario:** PASS - No deprecated fields used
