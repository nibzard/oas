# Deprecated Field Usage

This test case validates detection when a request includes fields marked as
deprecated in the OpenAPI specification.

**Request with deprecated field:**
```json
{"name": "John", "legacy_id": "OLD-123"}
```

**Issue:** Field `legacy_id` is marked as deprecated

**Scenario:** FAIL - Deprecated field detected
