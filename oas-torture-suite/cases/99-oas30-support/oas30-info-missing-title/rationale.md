# Test Case: Info Object Missing Title

## Purpose
Validates that the OpenAPI validator correctly rejects an OAS 3.0 document where the Info Object is missing the required `title` field.

## OpenAPI Specification Reference
According to the OpenAPI 3.0.3 specification (https://spec.openapis.org/oas/v3.0.3#info-object):

> "The Info object MUST contain a field named `title`."

This is a normative MUST requirement. The `title` field is mandatory and must be a non-empty string.

## Expected Behavior
The validator MUST:
1. Detect that the Info Object `title` field is missing
2. Emit an error with code `OAS30.INFO.MISSING_TITLE`
3. Report the location at `#/info`
4. Return a FAIL outcome

## Test Document Structure
The test document contains:
- `openapi` version field (3.0.3)
- `info` object with only `version` (missing `title`)
- `paths` object with a valid operation

This represents a malformed OpenAPI 3.0 document where the Info Object is missing the required `title` field.
