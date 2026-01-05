# Security Scheme Object - API Key Missing Required Name

## Purpose
Validates that a security scheme with type `apiKey` is rejected when the required `name` field is missing.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.18 (Security Scheme Object):
> For `type: apiKey`, the following properties are REQUIRED:
> - name (string): The name of the header, query or cookie parameter to be used.
> - in (string): The location of the API key. Valid values are "query", "header" or "cookie".

The specification further states:
> The API key authentication scheme uses a header, a query parameter or a cookie to identify the caller. The name of the header, query parameter or cookie is specified by the name property, and the location is specified by the in property.

## Test Case
This test case provides an OAS document with a Security Scheme Object of type `apiKey` that is missing the required `name` field. The document includes:
- A security scheme named `ApiKeyAuth` with `type: apiKey`
- The `in` field is present and set to `"header"` (valid location)
- The required `name` field is **missing** - this violates the spec requirement

Without the `name` field, the API key authentication scheme is incomplete. It specifies that the API key should be in a header, but does not specify which header name to use. This makes the security scheme unusable for API clients.

## Expected Behavior
Validators MUST reject this document with outcome `FAIL` and error code `OAS31.SEC.APIKEY_MISSING_NAME`. The error should point to the security scheme at `/components/securitySchemes/ApiKeyAuth`.

The validation error must indicate that:
1. The security scheme has `type: apiKey`
2. The required field `name` is missing
3. For apiKey type, the `name` field is required to specify the parameter name

## Related Test Cases
- (Existing PASS case): Valid API key security scheme with all required fields
- (Future FAIL case): API key security scheme missing `in` field (OAS31.SEC.APIKEY_MISSING_IN)
- (Existing FAIL case): HTTP bearer security scheme missing `scheme` field (OAS31.SEC.HTTP_SCHEME_REQUIRED)
- (Existing FAIL case): OAuth2 security scheme missing `flows` field (OAS31.SEC.OAUTH_FLOWS_REQUIRED)
