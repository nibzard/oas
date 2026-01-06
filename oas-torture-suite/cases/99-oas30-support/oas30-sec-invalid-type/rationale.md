# Test Case: Security Scheme Object Invalid Type

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a Security Scheme Object has an invalid `type` value.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#security-scheme-object):

> "The value of this field MUST be one of: \"apiKey\", \"http\", \"mutualTLS\", \"oauth2\", \"openIdConnect\"."

This is a normative MUST requirement. The `type` field must be one of the five allowed values.

## Expected Behavior
The validator MUST:
1. Detect that a Security Scheme Object `type` field has an invalid value
2. Emit an error with code `OAS30.SEC.INVALID_TYPE`
3. Report the location of the security scheme's `type` field
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A security scheme with `type: invalid_type` (not a valid value)

This represents a malformed OpenAPI 3.0 document where a Security Scheme Object has an invalid `type` value.
