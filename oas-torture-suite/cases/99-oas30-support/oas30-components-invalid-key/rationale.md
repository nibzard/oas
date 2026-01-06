# Test Case: Components Object Invalid Key Format

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a Components map key contains invalid characters.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#components-object):

> "All the fixed fields declared above are objects that MUST use keys that match the regular expression: `^[a-zA-Z0-9\\.\\-_]+$`."

This is a normative MUST requirement. Component map keys must only contain alphanumeric characters, dots, hyphens, and underscores.

## Expected Behavior
The validator MUST:
1. Detect that a Components map key contains invalid characters
2. Emit an error with code `OAS30.COMPONENTS.INVALID_KEY_FORMAT`
3. Report the location of the components section
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A components schema with key `User@Invalid` (contains `@` which is not allowed)

This represents a malformed OpenAPI 3.0 document where a Components map key contains invalid characters.
