# Security Scheme Object - HTTP Bearer Missing Scheme

## Purpose
Validates that HTTP bearer type security schemes include the required `scheme` field.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.18 (Security Scheme Object):
> For `type: http`, the following property is REQUIRED:
> - scheme (string): The name of the HTTP Authorization scheme to be used in the Authorization header as defined in RFC 7235. The values used MUST be registered in the IANA Authentication Scheme registry.

For HTTP bearer authentication specifically, the spec further states:
> For `bearer` (as defined in RFC 6750), the following properties MAY be used:
> - bearerFormat (string): A hint to the client to identify how the bearer token is formatted.

## Test Case
This test case provides an OAS document with a Security Scheme Object of type `http` intended for bearer authentication, but it is missing the required `scheme` field. The document includes:
- A security scheme named `BearerAuth` with `type: http`
- The `bearerFormat` field is present (optional for bearer schemes)
- The required `scheme` field is missing

While the `bearerFormat` field suggests this is meant to be a bearer scheme, the `scheme` field with value `"bearer"` is required per the specification for all HTTP security schemes.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.SEC.HTTP_SCHEME_REQUIRED` when a Security Scheme Object has `type: http` but is missing the required `scheme` field.

The error should be reported at the JSON Pointer location of the security scheme definition (e.g., `#/components/securitySchemes/BearerAuth`).

Note: This rule applies to all HTTP security schemes regardless of whether they use basic, bearer, or any other HTTP authentication scheme. The `scheme` field is always required.

## Related Test Cases
- (Future FAIL case): HTTP scheme missing `scheme` field (general case)
- (Future PASS case): HTTP bearer scheme with valid `scheme: bearer`
- (Future PASS case): HTTP basic scheme with valid `scheme: basic`
