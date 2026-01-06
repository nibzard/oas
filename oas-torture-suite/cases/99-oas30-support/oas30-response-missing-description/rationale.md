# Test Case: Response Object Missing Description

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a Response Object is missing the required `description` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#response-object):

> "A Response object MUST contain a field named `description`."

This is a normative MUST requirement. The `description` field is mandatory and must be a string.

## Expected Behavior
The validator MUST:
1. Detect that a Response Object `description` field is missing
2. Emit an error with code `OAS30.RESPONSE.MISSING_DESCRIPTION`
3. Report the location of the response (e.g., `#/paths/~1users/get/responses/200`)
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A response with `content` but missing `description`

This represents a malformed OpenAPI 3.0 document where a Response Object is missing the required `description` field.
