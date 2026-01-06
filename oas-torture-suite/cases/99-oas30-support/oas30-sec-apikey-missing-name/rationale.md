# Test Case: API Key Security Scheme Missing Name

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where an `apiKey` security scheme is missing the required `name` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#security-scheme-object):

> "For `type: \"apiKey\"`, the `name` field is REQUIRED."

This is a normative MUST requirement. The `name` field specifies the name of the header, query, or cookie parameter.

## Expected Behavior
The validator MUST:
1. Detect that an `apiKey` security scheme is missing the `name` field
2. Emit an error with code `OAS30.SEC.APIKEY_MISSING_NAME`
3. Report the location of the security scheme
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- An `apiKey` security scheme with `type` and `in` but missing `name`

This represents a malformed OpenAPI 3.0 document where an API Key security scheme is missing the required `name` field.
