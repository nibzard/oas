# Schema Drift - Wrong Field Type

This test case validates detection when response fields have different types
than specified in the schema.

**Drift response:**
```json
{"id": "1", "name": "John"}
```

**Issue:** Field `id` is string but schema specifies integer

**Scenario:** FAIL - Type mismatch detected (schema drift)
