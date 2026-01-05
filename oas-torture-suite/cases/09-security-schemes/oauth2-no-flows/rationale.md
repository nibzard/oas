# Security Scheme Object - OAuth2 Missing Flows

## Purpose
Validates that OAuth2 type security schemes include the required `flows` field.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.18 (Security Scheme Object):
> For `type: oauth2`, the following property is REQUIRED:
> - flows (OAuth Flows Object): An object containing the supported OAuth2 flows and the endpoints to obtain tokens.

The OAuth Flows Object defines configuration for the following OAuth2 authorization flows:
- `implicit` - Implicit flow (RFC 6749 Section 4.2)
- `password` - Resource Owner Password Credentials flow (RFC 6749 Section 4.3)
- `clientCredentials` - Client Credentials flow (RFC 6749 Section 4.4)
- `authorizationCode` - Authorization Code flow (RFC 6749 Section 4.1)

Each flow configuration includes endpoints and other required parameters such as:
- Authorization endpoint URL
- Token endpoint URL
- Refresh endpoint URL (optional)
- Scopes available for the flow

## Test Case
This test case provides an OAS document with a Security Scheme Object of type `oauth2` that is missing the required `flows` field. The document includes:
- A security scheme named `OAuth2Auth` with `type: oauth2`
- An optional `description` field is present
- The required `flows` field is missing

Without the `flows` field, clients cannot determine which OAuth2 flows are supported or where to obtain access tokens, making the security scheme non-functional.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.SEC.OAUTH_FLOWS_REQUIRED` when a Security Scheme Object has `type: oauth2` but is missing the required `flows` field.

The error should be reported at the JSON Pointer location of the security scheme definition (e.g., `#/components/securitySchemes/OAuth2Auth`).

Additional validation rules may apply to the `flows` object itself:
- At least one flow must be defined
- Each flow must have required endpoints (authorizationUrl, tokenUrl) as per its specification
- Scopes must be defined for each flow

## Related Test Cases
- (Future FAIL case): OAuth2 flows object empty (no flows defined)
- (Future FAIL case): OAuth2 flow missing required endpoint
- (Future PASS case): OAuth2 scheme with valid authorizationCode flow
- (Future PASS case): OAuth2 scheme with valid clientCredentials flow
