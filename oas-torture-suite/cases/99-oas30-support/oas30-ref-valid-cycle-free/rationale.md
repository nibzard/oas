# Valid Cycle-Free References

## Purpose
Validates that acyclic (non-circular) $ref references are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Reference Object:
> Reference Objects can reference other components. Circular references should be detected and reported.

## Test Case
This test case provides an OAS 3.0 document with valid acyclic references between schemas (User → Address). No cycles exist in the reference graph.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.REF.CYCLE_DETECTED errors.

## Related Test Cases
- FAIL cases would demonstrate circular reference detection
