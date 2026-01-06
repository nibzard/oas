# Test Case: Server Object Missing URL

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where a Server Object is missing the required `url` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#server-object):

> "A Server object MUST contain a field named `url`."

This is a normative MUST requirement. The `url` field is mandatory.

## Expected Behavior
The validator MUST:
1. Detect that a Server Object `url` field is missing
2. Emit an error with code `OAS30.STRUCT.SERVER_MISSING_URL`
3. Report the location of the server object
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with title and version
- A server object with `description` but missing `url`

This represents a malformed OpenAPI 3.0 document where a Server Object is missing the required `url` field.
