# Valid Minimal OAS 3.0 Document

This test case verifies that oas-verify correctly validates a minimal OpenAPI 3.0.3 document.

## Specification Reference

- OpenAPI 3.0.3 Specification: https://spec.openapis.org/oas/v3.0.3
- Required root fields: `openapi`, `info`, `paths` (OAS 3.0 §4.2)

## Test Coverage

This test verifies:
- Version detection correctly identifies OAS 3.0.x
- OAS 3.0 rule registry is loaded (excludes schema dialect mismatch rule)
- Minimal valid structure passes validation
- All structural requirements identical to OAS 3.1

## Key OAS 3.0 vs 3.1 Differences

- JSON Schema: OAS 3.0 uses Draft 05 (subset), 3.1 uses Draft 2020-12
- `nullable`: OAS 3.0 property, replaced in 3.1 by `type: ["null", ...]`
- `examples`: OAS 3.0 plural, 3.1 singular `example`
- `webhooks`: Not supported in OAS 3.0
