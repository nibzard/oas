# Valid Components Objects Test

## Purpose
Validates that a Components Object containing all standard subsections (schemas, parameters, responses, requestBodies, headers, securitySchemes, links, callbacks, pathItems) properly defined as objects passes validation.

## Specification Reference
OpenAPI Specification 3.1, Section 4.8.16 - Components Object

> "Components Object: A map of reusable objects. Each map entry MUST be a valid object that conforms to the specified object type."
>
> The Components Object contains the following fixed fields:
> - schemas: Map[string, Schema Object]
> - parameters: Map[string, Parameter Object]
> - responses: Map[string, Response Object]
> - requestBodies: Map[string, Request Body Object]
> - headers: Map[string, Header Object]
> - securitySchemes: Map[string, Security Scheme Object]
> - links: Map[string, Link Object]
> - callbacks: Map[string, Callback Object]
> - pathItems: Map[string, Path Item Object]

## Test Case Description
This test creates a valid OAS 3.1 document with a complete Components Object containing all nine standard subsections. Each subsection is properly defined as a mapping from string keys to their respective object types:

1. **schemas**: Contains `ExampleSchema` as a valid Schema Object
2. **parameters**: Contains `ExampleParameter` as a valid Parameter Object
3. **responses**: Contains `ExampleResponse` as a valid Response Object
4. **requestBodies**: Contains `ExampleRequestBody` as a valid Request Body Object
5. **headers**: Contains `ExampleHeader` as a valid Header Object
6. **securitySchemes**: Contains `ExampleSecurityScheme` as a valid Security Scheme Object
7. **links**: Contains `ExampleLink` as a valid Link Object
8. **callbacks**: Contains `ExampleCallback` as a valid Callback Object
9. **pathItems**: Contains `ExamplePathItem` as a valid Path Item Object

All subsection keys conform to the allowed format (no special characters requiring escaping).

## Expected Behavior
The validator should accept this document as valid. All Components subsections are properly structured as objects with valid entries. This test serves as the positive case complement to tests that validate specific component object violations (such as invalid key formats or non-object subsections).

## Related Rules
- OAS31.COMPONENTS.INVALID_KEY_FORMAT: This is the primary rule being validated in the positive case - all keys in this test use valid, unescaped formats
