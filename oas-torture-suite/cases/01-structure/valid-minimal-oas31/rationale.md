# Rationale

A minimal valid OpenAPI 3.1 document requires only three root fields:

1. **openapi** - The OpenAPI version string (must be "3.1.0" for OAS 3.1)
2. **info** - Metadata about the API (must contain at minimum `title` and `version`)
3. **paths** - The available paths and operations (may be empty object `{}`)

## Specification Reference

OpenAPI 3.1 Specification, Section 3: **Structure**:

> "A valid OpenAPI Document is a JSON object (or an equivalent YAML object) that contains three required fields:
>
> - **openapi** - The semantic version number of the OpenAPI Specification version that the document complies with
> - **info** - Provides metadata about the API
> - **paths** - The available paths and operations for the API"

## Test Purpose

This test validates that a document containing only the three required root fields, with minimal valid content, is accepted as a valid OpenAPI 3.1 document. This serves as a baseline positive test case.

Complementary to the FAIL tests for missing root fields (OAS31.STRUCT.MISSING_OPENAPI, OAS31.STRUCT.MISSING_INFO, OAS31.STRUCT.MISSING_PATHS), this test confirms the validator correctly accepts documents where all required fields are present.
