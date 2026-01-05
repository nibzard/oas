# OpenID Connect Security Scheme Missing Required URL Field

## Purpose
Tests that the validator correctly detects when an `openIdConnect` security scheme is missing the required `openIdConnectUrl` field.

## Specification Reference
OpenAPI Specification 3.1, Section 4.8.18 - Security Scheme Object:

> For the `openIdConnect` type, the following properties are REQUIRED:
> - `openIdConnectUrl` (string): The OpenID Connect URL to be used for authentication.

The specification explicitly requires the `openIdConnectUrl` field when `type: openIdConnect`. This field must contain a valid URL pointing to the OpenID Connect discovery endpoint (typically `/.well-known/openid-configuration`).

## Test Case Description
This test case defines an OpenAPI 3.1 document with a security scheme that has:
- `type: openIdConnect` (correctly set to OpenID Connect type)
- `description` field present (optional field)
- **Missing**: `openIdConnectUrl` field (REQUIRED per §4.8.18)

The security scheme is defined at `#/components/securitySchemes/OpenIDConnectAuth`.

## Expected Behavior
The validator MUST return a FAIL outcome with at least one error:
- **Rule ID**: `OAS31.SEC.OPENID_URL_REQUIRED`
- **Location**: `#/components/securitySchemes/OpenIDConnectAuth`
- **Severity**: ERROR
- **Message**: Should indicate that the `openIdConnectUrl` field is required for `openIdConnect` security schemes

## Related Test Cases
- **PASS counterpart**: `09-security-schemes/valid-openid-connect/` - demonstrates a valid OpenID Connect security scheme with all required fields
