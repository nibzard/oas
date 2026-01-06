# Rationale: Valid Component Types

This test case verifies that all Components Object subsections are properly defined as objects (not arrays, strings, or other invalid types).

## OpenAPI Specification Reference

According to [OAS 3.1 §4.8.16 Components Object](https://spec.openapis.org/oas/v3.1.0.html#components-object):

> The Components Object is a container for various reusable definitions. Each field MUST be an object.
>
> The following fixed fields are defined:
> - schemas: Schema Object
> - responses: Response Object
> - parameters: Parameter Object
> - examples: Example Object
> - requestBodies: Request Body Object
> - headers: Header Object
> - securitySchemes: Security Scheme Object
> - links: Link Object
> - callbacks: Callback Object
> - pathItems: Path Item Object

## Why This Is Valid

This document demonstrates a valid Components Object where all subsections are properly typed as objects:

1. **schemas**: Object containing Schema Object definitions
2. **responses**: Object containing Response Object definitions
3. **parameters**: Object containing Parameter Object definitions
4. **examples**: Object containing Example Object definitions
5. **requestBodies**: Object containing Request Body Object definitions
6. **headers**: Object containing Header Object definitions
7. **securitySchemes**: Object containing Security Scheme Object definitions
8. **links**: Object containing Link Object definitions
9. **callbacks**: Object containing Callback Object definitions
10. **pathItems**: Object containing Path Item Object definitions

The component keys (e.g., "UserById") are identifiers following the regex pattern `^[a-zA-Z0-9.\-_]+$` per OAS 3.1 §4.8.7, not actual path templates.

All subsections are objects with named entries, which is the required structure per the specification. No subsection is an array, string, number, or other invalid type.

## Test Case Coverage

This PASS case validates the OAS31.COMPONENTS.INVALID_TYPE rule by showing the correct structure.
