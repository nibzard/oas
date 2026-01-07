# OAS31.MULTISPEC.CIRCULAR_DEPENDENCY - Circular Dependency Test Case

## Description
This test case validates detection of circular dependencies across multiple OpenAPI specifications.

## Scenario
- spec-a.yaml references spec-b.yaml
- spec-b.yaml references spec-a.yaml
- This creates a circular dependency that must be detected

## Why This Should Fail
- Circular references create infinite loops during resolution
- Cannot deterministically resolve all dependencies
- Makes validation and canonicalization impossible
- MUST level violation - this is a critical error

## Expected Behavior
The validator should:
1. Build a dependency graph tracking all remote $ref targets
2. Detect cycles using depth-first search
3. Report the full circular path (e.g., A → B → A)
4. Provide refactoring suggestions

## Refactoring Options
- Extract shared components to a common spec (no circular refs)
- Inline the referenced schema
- Use schema composition (allOf, oneOf) instead of direct refs

## Related Specification
- OpenAPI Specification v3.1.0: https://spec.openapis.org/oas/v3.1.0.html#ref-schema
