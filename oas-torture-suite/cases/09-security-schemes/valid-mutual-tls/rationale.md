# Valid Mutual TLS Security Scheme

## Purpose
Validates a mutual TLS security scheme.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.17 (Security Scheme Object):
> The `type` field MUST be one of: apiKey, http, mutualTLS, oauth2, openIdConnect

## Test Case
This test case provides an OAS document with a mutualTLS security scheme. This is the simplest security scheme type as it requires only the type field.

## Expected Behavior
Validators MUST report PASS outcome. The mutualTLS type is valid and requires no additional fields.

## Related Test Cases
- `valid-apikey` (PASS): Tests apiKey security scheme
- `valid-http` (PASS): Tests HTTP security scheme
- `valid-oauth2` (PASS): Tests OAuth2 security scheme
