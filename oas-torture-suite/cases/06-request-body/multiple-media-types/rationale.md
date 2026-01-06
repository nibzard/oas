# Test Case Rationale

## Purpose
Verify that multiple media types in a single request body are valid and properly structured.

## Scenario
This test case validates an endpoint that accepts three different content types (JSON, plain text, and XML) with different schema structures. This tests the ability to handle complex content negotiation scenarios.

## Expected Behavior
- **Outcome**: PASS
- **Why**: OpenAPI 3.1 allows multiple media types in a request body, each with their own schema definition

## Related Rules
- Rule ID: OAS31.REQUESTBODY.CONTENT_REQUIRED
- Spec reference: https://spec.openapis.org/oas/v3.1.0.html#request-body-object