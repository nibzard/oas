# Test Case: Request Body Object Missing Content

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a RequestBody Object is missing the required `content` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#request-body-object):

> "A Request Body object MUST contain a field named `content`."

This is a normative MUST requirement. The `content` field is mandatory.

## Expected Behavior
The validator MUST:
1. Detect that a RequestBody Object `content` field is missing
2. Emit an error with code `OAS30.REQUESTBODY.CONTENT_REQUIRED`
3. Report the location of the request body
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A request body with `description` but missing `content`

This represents a malformed OpenAPI 3.0 document where a RequestBody Object is missing the required `content` field.
