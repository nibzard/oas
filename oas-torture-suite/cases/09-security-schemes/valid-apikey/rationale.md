# Security Scheme Object - Valid API Key

## Purpose
Validates that a properly configured API key security scheme passes validation when all required fields are present.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.18 (Security Scheme Object):
> For `type: apiKey`, the following properties are REQUIRED:
> - name (string): The name of the header, query or cookie parameter to be used.
> - in (string): The location of the API key. Valid values are "query", "header" or "cookie".

The specification further states:
> The API key authentication scheme uses a header, a query parameter or a cookie to identify the caller. The name of the header, query parameter or cookie is specified by the name property, and the location is specified by the in property.

## Test Case
This test case provides a valid OAS document with a Security Scheme Object of type `apiKey` that includes all required fields. The document includes:
- A security scheme named `ApiKeyAuth` with `type: apiKey`
- The required `name` field set to `"X-API-Key"` (a header name)
- The required `in` field set to `"header"` (valid location)
- Both required fields are present and contain valid values

This represents the minimal valid configuration for an apiKey security scheme. The scheme specifies that API clients should include an `X-API-Key` header with their API key value when making requests.

## Expected Behavior
Validators MUST accept this document with outcome `PASS`. The security scheme contains all required fields for the `apiKey` type:
- `type: apiKey` - valid type value
- `name: X-API-Key` - non-empty string specifying the parameter name
- `in: header` - valid location value (one of: query, header, cookie)

No errors should be reported for this test case.

## Related Test Cases
- (Future FAIL case): API key security scheme missing `name` field (OAS31.SEC.APIKEY_MISSING_NAME)
- (Future FAIL case): API key security scheme missing `in` field (OAS31.SEC.APIKEY_MISSING_IN)
- (Existing FAIL case): HTTP bearer security scheme missing `scheme` field (OAS31.SEC.HTTP_SCHEME_REQUIRED)
- (Existing FAIL case): OAuth2 security scheme missing `flows` field (OAS31.SEC.OAUTH_FLOWS_REQUIRED)
