# Test Case Rationale

## Purpose
Verify that wildcard media types "*/*" are valid in OpenAPI 3.1 for both request and response content.

## Scenario
This test case validates a file upload endpoint that accepts any content type (*/*) in the request body and returns a response with any content type. This tests edge case handling for media type wildcards.

## Expected Behavior
- **Outcome**: PASS
- **Why**: Wildcard media types are explicitly supported in OpenAPI 3.1 and should be valid for both request and response content

## Related Rules
- Rule ID: OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE
- Spec reference: https://spec.openapis.org/oas/v3.1.0.html#media-type-object