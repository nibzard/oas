# Security Scheme Object - HTTP Missing Scheme

## Purpose
Validates that HTTP type security schemes include the required `scheme` field.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.18 (Security Scheme Object):
> For `type: http`, the following property is REQUIRED:
> - scheme (string): The name of the HTTP Authorization scheme to be used in the Authorization header as defined in RFC 7235. The values used MUST be registered in the IANA Authentication Scheme registry.

The IANA Authentication Scheme registry defines schemes such as:
- `basic` (RFC 7617)
- `bearer` (RFC 6750)
- `digest` (RFC 7616)
- And others registered with IANA

## Test Case
This test case provides an OAS document with a Security Scheme Object of type `http` that is missing the required `scheme` field. The document includes:
- A security scheme named `BasicAuth` with `type: http`
- An optional `description` field is present
- The required `scheme` field is missing

While the name "BasicAuth" suggests this is meant to be a basic authentication scheme, the `scheme` field with value `"basic"` is required per the specification for all HTTP security schemes.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.SEC.HTTP_SCHEME_REQUIRED` when a Security Scheme Object has `type: http` but is missing the required `scheme` field.

The error should be reported at the JSON Pointer location of the security scheme definition (e.g., `#/components/securitySchemes/BasicAuth`).

Note: The `scheme` value must be a valid IANA-registered HTTP authentication scheme. Additional validation may check for known schemes (basic, bearer, digest, etc.), but the minimum requirement is that the field is present.

## Related Test Cases
- (Future FAIL case): HTTP scheme with invalid `scheme` value (not IANA-registered)
- (Future PASS case): HTTP scheme with valid `scheme: basic`
- (Future PASS case): HTTP scheme with valid `scheme: bearer`
- (Future FAIL case): HTTP bearer scheme missing `scheme` (bearer-specific variant)
