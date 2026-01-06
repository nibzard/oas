# Test Case: Path Item Object With Reserved Property Name

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a Path Item Object uses a reserved property name (`$ref`) as a regular property alongside HTTP methods.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#path-item-object):

> "A Path Item object MAY contain the fields... `$ref`" and "$ref is used to reference..."

However, when `$ref` is present, it should be the only property. The spec states that Path Item Object properties that are HTTP method names must not conflict with `$ref` usage. In OAS 3.0, having both `$ref` and HTTP methods is problematic.

## Expected Behavior
The validator MUST:
1. Detect that a Path Item Object has a reserved property name used incorrectly
2. Emit an error with code `OAS30.PATHS.RESERVED_OPERATION_NAME`
3. Report the location of the path item
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A path item with both `$ref` and `get` method (problematic)

This represents a malformed OpenAPI 3.0 document where a Path Item Object incorrectly mixes `$ref` with HTTP method definitions.
