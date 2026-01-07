# OAS31.MULTISPEC.VERSION_MISMATCH - Version Mismatch Test Case

## Description
This test case validates detection of OpenAPI version mismatches between the main specification and remote referenced specifications.

## Scenario
The main specification is OAS 3.1.0, but it references a remote specification that is OAS 3.0.0. This creates a version mismatch that should be detected and reported as a warning (SHOULD level).

## Why This Should Fail
- The main spec uses OpenAPI 3.1.0
- The remote spec uses OpenAPI 3.0.0
- Mixing different OpenAPI versions can lead to incompatibilities
- Schema validation differs between 3.0 and 3.1 (JSON Schema versions)

## Related Specification
- OpenAPI Specification v3.1.0: https://spec.openapis.org/oas/v3.1.0.html
- Remote $ref resolution: https://spec.openapis.org/oas/v3.1.0.html#ref-schema
