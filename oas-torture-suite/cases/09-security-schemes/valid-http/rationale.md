# Security Scheme Object - Valid HTTP

## Purpose
Validates that properly configured HTTP security schemes pass validation when all required fields are present.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.18 (Security Scheme Object):
> For `type: http`, the following property is REQUIRED:
> - scheme (string): The name of the HTTP Authorization scheme to be used in the Authorization header as defined in RFC 7235.
> The value MUST be either "bearer" or a registered HTTP authentication scheme as defined in the IANA HTTP Authentication Scheme Registry.

The specification further states:
> The HTTP authentication scheme uses the Authorization header as defined in RFC 7235. The HTTP Security Scheme MUST contain the property scheme with the value of the HTTP authentication scheme name.

## Test Case
This test case provides a valid OAS document with Security Scheme Objects of type `http` that include all required fields. The document includes two HTTP security schemes:

1. **BearerAuth**: An HTTP security scheme using the `bearer` authentication scheme (commonly used for JWT/OAuth2 tokens)
   - `type: http` - valid type value
   - `scheme: bearer` - required field, valid scheme name

2. **BasicAuth**: An HTTP security scheme using the `basic` authentication scheme (standard HTTP Basic Authentication)
   - `type: http` - valid type value
   - `scheme: basic` - required field, valid scheme name (IANA-registered)

Both schemes demonstrate valid configurations for HTTP-based authentication. The `scheme` field is required for HTTP security schemes and must contain either "bearer" or an IANA-registered HTTP authentication scheme name.

## Expected Behavior
Validators MUST accept this document with outcome `PASS`. Both security schemes contain all required fields for the `http` type:
- `type: http` - valid type value
- `scheme: bearer` and `scheme: basic` - valid scheme values (bearer is explicitly allowed; basic is IANA-registered)

No errors should be reported for this test case.

## Related Test Cases
- (Existing FAIL case): HTTP security scheme missing `scheme` field (OAS31.SEC.HTTP_SCHEME_REQUIRED)
- (Existing PASS case): API key security scheme with required fields (OAS31.SEC.APIKEY_MISSING_NAME, OAS31.SEC.APIKEY_MISSING_IN)
- (Existing FAIL case): OAuth2 security scheme missing `flows` field (OAS31.SEC.OAUTH_FLOWS_REQUIRED)
