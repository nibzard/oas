# Security Scheme Object - Valid OAuth2

## Purpose
Validates that properly configured OAuth2 security schemes pass validation when all required fields are present.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.18 (Security Scheme Object):
> For `type: oauth2`, the following property is REQUIRED:
> - flows (OAuth Flows Object): An object containing the configuration information for the supported OAuth flows.

The specification further defines OAuth Flows Object (Section 4.8.19):
> A map containing the supported OAuth flows and their configuration information. Each OAuth flow object MAY contain the following properties:
> - authorizationUrl (string): The authorization URL to be used for implicit and authorizationCode flows.
> - tokenUrl (string): The token URL to be used for password, clientCredentials, and authorizationCode flows.
> - refreshUrl (string): The URL to be used for obtaining refresh tokens.
> - scopes (map[string, string]): The available scopes for the OAuth2 security scheme.

## Test Case
This test case provides a valid OAS document with Security Scheme Objects of type `oauth2` that include all required fields. The document includes an OAuth2 security scheme with two configured flows:

1. **implicit flow**: OAuth2 implicit grant flow
   - `type: oauth2` - valid type value
   - `flows.implicit.authorizationUrl` - required for implicit flow
   - `flows.implicit.scopes` - required map of scope names to descriptions

2. **authorizationCode flow**: OAuth2 authorization code grant flow
   - `flows.authorizationCode.authorizationUrl` - required for authorization code flow
   - `flows.authorizationCode.tokenUrl` - required for authorization code flow
   - `flows.authorizationCode.scopes` - required map of scope names to descriptions

The `flows` object is the single required property for OAuth2 security schemes. Within each flow type, certain properties are required (authorizationUrl and/or tokenUrl, plus scopes).

## Expected Behavior
Validators MUST accept this document with outcome `PASS`. The security scheme contains all required fields for the `oauth2` type:
- `type: oauth2` - valid type value
- `flows` - required OAuth Flows Object containing valid flow configurations

No errors should be reported for this test case.

## Related Test Cases
- (Existing PASS case): API key security scheme with required fields (OAS31.SEC.APIKEY_MISSING_NAME, OAS31.SEC.APIKEY_MISSING_IN)
- (Existing PASS case): HTTP security scheme with required fields (OAS31.SEC.HTTP_SCHEME_REQUIRED)
- (Existing FAIL case): OAuth2 security scheme missing `flows` field (OAS31.SEC.OAUTH_FLOWS_REQUIRED)
