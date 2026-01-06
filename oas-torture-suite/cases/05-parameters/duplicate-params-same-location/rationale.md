# Duplicate Parameters with Same Name and Location

## Purpose
Validates that operation parameters MUST NOT contain duplicate (name, location) combinations.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.15 (Parameter Object):
> Operation parameters list MUST NOT contain duplicate (name, location) combinations.

## Test Case
This test case provides an OpenAPI document with a GET operation that has two parameters with the same name "userId" and the same location "query". This creates ambiguity and is explicitly forbidden by the specification.

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.PARAMETER.DUPLICATE_PARAMETERS` when an operation's parameters list contains duplicate (name, location) combinations.

## Related Test Cases
- `valid-query-param` (PASS): Valid operation with unique parameters
- `duplicate-parameters` (FAIL): Tests another duplicate parameter scenario
