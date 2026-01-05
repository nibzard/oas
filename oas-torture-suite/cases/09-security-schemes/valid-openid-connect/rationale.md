# Security Scheme Object - Valid OpenID Connect

## Purpose
Validates that properly configured OpenID Connect security schemes pass validation when all required fields are present.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.18 (Security Scheme Object):
> For `type: openIdConnect`, the following property is REQUIRED:
> - openIdConnectUrl (string): OpenID Connect discovery URL.

The specification further requires:
> This URL MUST be in the form of a URL (RFC 3986, Section 3).

## Test Case
This test case provides a valid OAS document with a Security Scheme Object of type `openIdConnect` that includes all required fields:

1. **OpenID Connect security scheme**: OpenID Connect authentication
   - `type: openIdConnect` - valid type value
   - `openIdConnectUrl` - required discovery URL in the form of a URL (RFC 3986, Section 3)

The `openIdConnectUrl` field is the single required property for OpenID Connect security schemes. It should point to the OpenID Connect discovery endpoint (typically `/.well-known/openid-configuration`).

## Expected Behavior
Validators MUST accept this document with outcome `PASS`. The security scheme contains all required fields for the `openIdConnect` type:
- `type: openIdConnect` - valid type value
- `openIdConnectUrl` - required discovery URL

No errors should be reported for this test case.

## Related Test Cases
- (Existing PASS case): API key security scheme with required fields (OAS31.SEC.APIKEY_MISSING_NAME, OAS31.SEC.APIKEY_MISSING_IN)
- (Existing PASS case): HTTP security scheme with required fields (OAS31.SEC.HTTP_SCHEME_REQUIRED)
- (Existing PASS case): OAuth2 security scheme with required fields (OAS31.SEC.OAUTH_FLOWS_REQUIRED)
- (Existing FAIL case): OpenID Connect security scheme missing `openIdConnectUrl` field (OAS31.SEC.OPENID_CONNECT_URL_REQUIRED)
