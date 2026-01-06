# OAS 3.0 Missing Required Info Field

This test case verifies that oas-verify correctly detects a missing `info` field in an OpenAPI 3.0.3 document.

## Specification Reference

- OpenAPI 3.0.3 Specification §4.2: https://spec.openapis.org/oas/v3.0.3#oasObject
- The `info` field is REQUIRED in all OAS versions (3.0, 3.1, 3.2)

## Test Coverage

This test verifies:
- OAS 3.0 documents require the same root fields as OAS 3.1
- Version detection correctly identifies OAS 3.0.x
- Structural validation rules apply consistently across versions
- Error code OAS31.STRUCT.MISSING_INFO is raised for OAS 3.0 documents

## Rationale

The structural requirements for root fields are identical across OAS 3.0 and 3.1:
- `openapi`: REQUIRED (version string)
- `info`: REQUIRED (metadata object)
- `paths`: REQUIRED (API paths)
- `servers`: OPTIONAL (server definitions)
- `components`: OPTIONAL (reusable components)
- `security`: OPTIONAL (security requirements)
- `tags`: OPTIONAL (tag definitions)
- `externalDocs`: OPTIONAL (external documentation)

This test ensures that the OAS 3.0 rule registry correctly enforces these requirements.
