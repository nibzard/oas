# Schema Drift - Missing Required Field

This test case validates detection when required fields are missing from
the API response.

**Drift response:**
```json
{"id": 1}
```

**Issue:** Required field `name` is missing

**Scenario:** FAIL - Required field missing (schema drift)
