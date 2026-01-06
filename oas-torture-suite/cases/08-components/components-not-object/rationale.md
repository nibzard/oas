# Components Object Invalid Type

## Purpose
Validates that Components Object subsections must be objects, not arrays, strings, or other types.

## Specification Reference
OpenAPI 3.1 Specification Section 5.1 (Components Object):
> Components subsections (schemas, parameters, responses, etc.) MUST be objects, not arrays, strings, or other types.

## Test Case
This test case provides an OAS document where the `components.schemas` field is an array instead of an object. This violates the requirement that components subsections must be objects.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.COMPONENTS.INVALID_TYPE` when a components subsection is not an object. The error should point to the specific subsection that has an invalid type.

## Related Test Cases
- `components-invalid-key` (FAIL): Tests invalid component key names
- `valid-components-objects` (PASS): Tests properly structured components
- `valid-components-all-maps` (PASS): Tests all components as proper maps