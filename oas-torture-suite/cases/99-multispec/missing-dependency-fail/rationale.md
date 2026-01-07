# OAS31.MULTISPEC.MISSING_DEPENDENCY - Missing Dependency Test Case

## Description
This test case validates detection of missing remote dependencies referenced in the OpenAPI specification.

## Scenario
The main specification references a remote specification that does not exist in the dependency registry (either not loaded or URL is incorrect).

## Why This Should Fail
- Remote $ref target cannot be resolved
- The dependency registry does not contain the referenced spec
- Makes validation impossible - cannot verify schema correctness
- MUST level violation - this is a critical error

## Expected Behavior
The validator should:
1. Attempt to load all remote $ref dependencies
2. Check the dependency registry for each remote URL
3. Report missing dependencies with the URL that failed to resolve
4. Provide actionable suggestions (check URL, ensure spec is loaded)

## Common Causes
- Typo in the remote URL
- Remote spec not included in validation
- Network failure (if remote loading enabled)
- File not found at the specified path

## Related Specification
- OpenAPI Specification v3.1.0: https://spec.openapis.org/oas/v3.1.0.html#ref-schema
