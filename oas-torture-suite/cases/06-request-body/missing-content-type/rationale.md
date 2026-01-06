# Test Case Rationale

## Purpose
Verify that requestBody must have a content field in OpenAPI 3.1.

## Scenario
This test case creates a request body that has description and required fields but is missing the mandatory content field. This tests a common validation error that developers might encounter.

## Expected Behavior
- **Outcome**: FAIL
- **Why**: The requestBody object is required to have a content field that defines the media types and their schemas

## Related Rules
- Rule ID: OAS31.REQUESTBODY.CONTENT_REQUIRED
- Spec reference: https://spec.openapis.org/oas/v3.1.0.html#request-body-object