# Schema Drift - Extra Field in Response

This test case validates detection of schema drift when the API response
contains fields not defined in the OpenAPI schema.

**Drift response:**
```json
{"id": 1, "name": "John", "email": "john@example.com"}
```

**Issue:** Field `email` is not defined in the schema

**Scenario:** FAIL - Extra field detected (schema drift)
