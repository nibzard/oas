# Valid Components with All Maps

## Purpose
Validates a components object with all possible component maps using valid key names.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.15 (Components Object):
> Component map keys MUST match the regex pattern ^[a-zA-Z0-9.\-_]+$

## Test Case
This test case provides an OAS document with a components object containing all possible maps (schemas, responses, parameters, examples, requestBodies, headers, securitySchemes, links, callbacks, pathItems), each with a valid key name matching the required pattern.

## Expected Behavior
Validators MUST report PASS outcome. All component keys match the required pattern.

## Related Test Cases
- `components-invalid-key` (FAIL): Tests invalid component key format
- `valid-components-objects` (PASS): Tests basic components usage
