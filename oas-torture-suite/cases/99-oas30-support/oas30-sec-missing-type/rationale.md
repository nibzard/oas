# Test Case: Security Scheme Object Missing Type

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a Security Scheme Object is missing the required `type` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#security-scheme-object):

> "A Security Scheme object MUST contain a field named `type`."

This is a normative MUST requirement. The `type` field is mandatory and specifies the type of security scheme.

## Expected Behavior
The validator MUST:
1. Detect that a Security Scheme Object `type` field is missing
2. Emit an error with code `OAS30.SEC.MISSING_TYPE`
3. Report the location of the security scheme
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A security scheme with `scheme` but missing `type`

This represents a malformed OpenAPI 3.0 document where a Security Scheme Object is missing the required `type` field.
