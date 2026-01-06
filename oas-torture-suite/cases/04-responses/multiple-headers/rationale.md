# Test Case Rationale

## Purpose
Verify that response headers can contain multiple fields with different types and formats.

## Scenario
This test case validates a response with multiple custom headers (rate limiting, content type, cache control) with different schema types and formats. This tests comprehensive header validation including examples and data types.

## Expected Behavior
- **Outcome**: PASS
- **Why**: OpenAPI 3.1 supports multiple response headers with various schema types, formats, and examples

## Related Rules
- Rule ID: OAS31.RESPONSE.MISSING_DESCRIPTION
- Spec reference: https://spec.openapis.org/oas/v3.1.0.html#response-object