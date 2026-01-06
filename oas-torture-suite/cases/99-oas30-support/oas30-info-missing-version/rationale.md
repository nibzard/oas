# Test Case: Info Object Missing Version

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where the Info Object is missing the required `version` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#info-object):

> "The Info object MUST contain a field named `version`."

This is a normative MUST requirement. The `version` field is mandatory and must be a non-empty string.

## Expected Behavior
The validator MUST:
1. Detect that the Info Object `version` field is missing
2. Emit an error with code `OAS30.INFO.MISSING_VERSION`
3. Report the location at `#/info`
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with only `title` (missing `version`)
- `paths` object with a valid operation

This represents a malformed OpenAPI 3.0 document where the Info Object is missing the required `version` field.
