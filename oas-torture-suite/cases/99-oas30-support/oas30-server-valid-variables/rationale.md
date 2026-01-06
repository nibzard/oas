# Valid Server With Variables

## Purpose
Validates that Server Objects can contain properly defined variable substitutions.

## Specification Reference
OpenAPI 3.0 Specification Section Server Object:
> Server URLs can be templated with variables that must have default values and optional enum/description.

## Test Case
This test case provides an OAS 3.0 document with a Server Object containing two variables (username, port), each with default values, descriptions, and enum constraints.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.SERVERS.VALID_VARIABLES errors.

## Related Test Cases
- FAIL case would test invalid variable definitions (missing default, invalid enum, etc.)
