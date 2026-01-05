# Components Schemas Not an Object

## Purpose
Validates that the `components.schemas` field MUST be an object (map), not a string, array, or other type.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.16 (Components Object):
> The Components Object is a JSON object that defines reusable components. Each field in the Components Object MUST be a JSON object...

The specification explicitly states that all Components subsections (schemas, parameters, responses, requestBodies, headers, securitySchemes, links, callbacks, pathItems) MUST be objects/maps, not arrays or primitive types.

## Test Case
This test case provides an OAS document where `components.schemas` is incorrectly defined as a string instead of an object:

```yaml
components:
  schemas: "this-should-be-an-object-not-a-string"
```

## Expected Behavior
Validators MUST reject this document with outcome FAIL and report error with rule `OAS31.COMPONENTS.INVALID_TYPE`.

Error details:
- **rule_id**: OAS31.COMPONENTS.INVALID_TYPE
- **json_pointer**: #/components/schemas
- **message**: Clear indication that schemas must be an object, not the actual type found
- **level**: ERROR

## Rationale
The Components Object uses a map structure where each key is a component name and each value is the component definition. This pattern requires:
- `schemas` → object mapping schema names to Schema Objects
- `parameters` → object mapping parameter names to Parameter Objects
- `responses` → object mapping response names to Response Objects
- etc.

Allowing non-object types would break this fundamental structure and make the Components Object unusable for its intended purpose.

## Test Variations
Other invalid types that should also be rejected:
- Array: `schemas: []`
- Number: `schemas: 123`
- Boolean: `schemas: true`
- Null: `schemas: null`

All of these should trigger OAS31.COMPONENTS.INVALID_TYPE.

## Related Test Cases
- `valid-components-objects` (PASS): All components subsections properly defined as objects
- `valid-components-all-maps` (PASS): All 9 standard subsections as objects
- `components-invalid-key` (FAIL): Tests invalid key format within valid object structure
