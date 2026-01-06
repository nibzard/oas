# Edge Case - Nested Schema Drift

This test case validates detection of schema drift in nested objects.
Drift can occur at any nesting level.

**Drift response:**
```json
{"user": {"id": 1, "name": "John", "extra": "field"}}
```

**Issue:** Extra field in nested object

**Scenario:** FAIL - Nested schema drift detected
