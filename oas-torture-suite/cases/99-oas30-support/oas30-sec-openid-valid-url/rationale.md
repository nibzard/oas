# Valid OpenID Connect With URL

## Purpose
Validates that openIdConnect security schemes with openIdConnectUrl fields are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Security Scheme Object:
> For type: openIdConnect, the openIdConnectUrl field is REQUIRED.

## Test Case
This test case provides an OAS 3.0 document with an openIdConnect security scheme containing a valid openIdConnectUrl field.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.SEC.OPENID_URL_REQUIRED errors.

## Related Test Cases
- FAIL case would test missing openIdConnectUrl field
