# Valid OAuth2 With Flows

## Purpose
Validates that oauth2 security schemes with flows fields are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Security Scheme Object:
> For type: oauth2, the flows field is REQUIRED.

## Test Case
This test case provides an OAS 3.0 document with an oauth2 security scheme containing all four OAuth2 flow types: implicit, password, clientCredentials, and authorizationCode.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.SEC.OAUTH_FLOWS_REQUIRED errors.

## Related Test Cases
- FAIL case would test missing flows field
