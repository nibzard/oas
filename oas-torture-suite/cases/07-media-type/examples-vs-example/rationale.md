# Test Case Rationale

## Purpose
Verify that both 'examples' and 'example' fields are valid in media type objects for request and response content.

## Scenario
This test case validates a request body with 'examples' (array of examples with summaries) and a response with 'example' (single example). This tests the distinction between the two different example fields in OpenAPI 3.1.

## Expected Behavior
- **Outcome**: PASS
- **Why**: OpenAPI 3.1 supports both 'examples' (array of Example objects) and 'example' (single value) in media type objects

## Related Rules
- Rule ID: OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE
- Spec reference: https://spec.openapis.org/oas/v3.1.0.html#media-type-object