# Components Subsection Not An Object

## Purpose
Validates that Components subsections (schemas, parameters, responses, etc.) MUST be objects, not arrays or other types.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.19 (Components Object):
> Components subsections (schemas, parameters, responses, etc.) MUST be objects, not arrays, strings, or other types.

## Test Case
This test case provides an OpenAPI document where the `components.schemas` field is an empty array `[]` instead of an object. The schemas field MUST be a map/object that holds named Schema Objects.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.COMPONENTS.INVALID_TYPE` when a Components subsection is not an object type.

## Related Test Cases
- `valid-components-objects` (PASS): Valid Components with object-type subsections
- `valid-components-all-maps` (PASS): Valid Components with all subsections as maps
