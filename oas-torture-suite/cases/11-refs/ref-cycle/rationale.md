# Circular Reference Detection

## Purpose
Validates that validators correctly detect and report circular references in $ref chains. Circular references create infinite loops during reference resolution and must be detected to prevent validator crashes and non-terminating behavior.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.20 (Reference Object):
> The $ref property is a string value representing a URI reference to the location of the JSON being referenced, and the structure it represents is replaced by the referenced structure.

While the spec does not explicitly forbid circular references, the normative requirement for valid reference resolution implicitly requires cycle detection:

OpenAPI 3.1 Specification Section 4.8.20 (Reference Object):
> The referenced JSON MUST be valid according to the specification for the target structure.

A circular reference cannot be validly resolved because:
1. Resolution would never terminate
2. The resulting structure would be infinitely recursive
3. No valid finite JSON Schema representation exists

## Test Case
This test case provides an OAS document with two schemas in components that reference each other, creating a direct circular reference:

**The reference chain:**
1. Path `/users` GET response schema references `#/components/schemas/SchemaA`
2. `SchemaA` contains a property `schemaB` that references `#/components/schemas/SchemaB`
3. `SchemaB` contains a property `schemaA` that references `#/components/schemas/SchemaA` (back to step 2)

This creates the cycle: `SchemaA -> SchemaB -> SchemaA`

**Document structure:**
- Path `/users` with GET operation returning JSON
- Response schema references `SchemaA`
- `SchemaA` has a `$ref` to `SchemaB`
- `SchemaB` has a `$ref` back to `SchemaA` (creating the cycle)

## Expected Behavior
Validators MUST reject this document with outcome FAIL. The validator MUST detect the circular reference during $ref resolution and report an error with rule OAS31.REF.CYCLE_DETECTED.

Error details:
- **rule_id**: OAS31.REF.CYCLE_DETECTED
- **json_pointer**: Location where the cycle was first detected (typically the entry point)
- **message**: Clear description of the cycle path for debugging
- **level**: ERROR

## Implementation Notes
Validators should implement cycle detection by:
1. Maintaining a visited stack during reference resolution
2. Checking if a reference target is already in the current resolution path
3. Reporting the full cycle path when detected (e.g., "SchemaA -> SchemaB -> SchemaA")
4. Failing fast rather than attempting to continue resolution

Cycle detection is a safety requirement:
- Prevents infinite loops and stack overflow
- Ensures deterministic validation runtime
- Protects against malicious documents designed to cause DoS
- Enables bounded resource usage (max depth, max count)

## Cycle Types
This test covers a **two-node cycle** (direct mutual reference). Other cycle patterns validators should detect:
- **Self-cycle**: A schema references itself directly
- **Multi-node cycle**: A -> B -> C -> A
- **Indirect cycles**: Through different component types (e.g., schema -> parameter -> schema)

## Related Test Cases
- `valid-local-ref` (PASS): Tests correctly structured and resolvable local $ref
- `ref-not-found` (FAIL): Tests $ref to non-existent target
- `ref-missing-dollar-ref` (FAIL): Tests Reference Object missing required $ref field
