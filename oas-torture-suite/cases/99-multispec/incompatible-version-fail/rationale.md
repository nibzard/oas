# OAS31.MULTISPEC.INCOMPATIBLE_VERSION - Incompatible Version Test Case

## Description
This test case validates detection of incompatible OpenAPI versions between specifications that use different schema structures.

## Scenario
The main specification is OAS 3.1.0, but it references a remote specification using OAS 3.0.0. The incompatibility arises from:
- OAS 3.0 uses `#/definitions/` for schemas
- OAS 3.1 uses `#/components/schemas/` for schemas
- Different JSON Schema dialects (Draft 4 vs Draft 2020-12)

## Why This Should Fail
- Structural incompatibility between OAS 3.0 and 3.1
- Schema reference paths differ between versions
- JSON Schema validation keywords differ
- Mixing versions can lead to unexpected validation results
- SHOULD level violation - warning rather than error

## Key Differences Between OAS 3.0 and 3.1
| Feature | OAS 3.0 | OAS 3.1 |
|---------|---------|---------|
| Schema location | `#/definitions/` | `#/components/schemas/` |
| JSON Schema | Draft 4 | Draft 2020-12 |
| `nullable` | Separate property | `type: ["null", "..."]` |
| `exclusive*` numerics | Not supported | Supported |

## Expected Behavior
The validator should:
1. Detect version mismatches that cause structural incompatibility
2. Identify specific incompatibilities (e.g., reference path format)
3. Provide warnings with actionable upgrade suggestions
4. Allow the validation to proceed but flag potential issues

## Resolution Options
- Upgrade remote spec to OAS 3.1
- Downgrade main spec to OAS 3.0
- Use a compatibility layer or adapter
- Manually translate schemas between versions

## Related Specification
- OpenAPI Specification v3.1.0: https://spec.openapis.org/oas/v3.1.0.html
- OpenAPI Specification v3.0.0: https://spec.openapis.org/oas/v3.0.0.html
