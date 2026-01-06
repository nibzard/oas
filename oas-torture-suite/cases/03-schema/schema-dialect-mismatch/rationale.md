# Schema Dialect Mismatch

## Purpose
Validates that schema dialect mismatches are detectable and reported. This occurs when a schema explicitly declares a JSON Schema dialect via `$schema` but uses keywords not available in that declared version.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.24 (Schema Object):
> The Schema Object allows the definition of input and output data types. The $schema keyword MAY be used to explicitly declare the JSON Schema dialect...

OpenAPI 3.1 Specification Section 4.8.24 (Schema Dialect):
> If the $schema keyword is present, its value MUST be a valid JSON Schema dialect URI. The schema dialect determines which keywords are available and how they are interpreted.

By default, OAS 3.1 uses **JSON Schema Draft 2020-12**.

## Test Case
This test case demonstrates a dialect mismatch where:
1. The schema explicitly declares `$schema: http://json-schema.org/draft-07/schema#`
2. But uses `dependentSchemas`, which is a **Draft 2020-12** keyword
3. The `dependentSchemas` keyword does not exist in Draft 7

```yaml
schema:
  $schema: http://json-schema.org/draft-07/schema#
  type: object
  dependentSchemas:  # ← Not valid in Draft 7!
    name:
      required: [age]
```

## Expected Behavior
- **Outcome**: PASS (validation succeeds but with a warning)
- **Why**: The OAS31.SCHEMA.DIALECT_MISMATCH rule is a SHOULD-level rule (WARNING severity)
- **Note**: This test verifies that the warning is correctly reported, but since WARN-level issues don't cause validation failure, the overall outcome is PASS

The warning details (for verification):
- **rule_id**: OAS31.SCHEMA.DIALECT_MISMATCH
- **json_pointer**: Location of the schema with mismatch
- **message**: Identify the declared dialect and the incompatible keyword(s)
- **level**: WARNING (this is a SHOULD level rule)

## Rationale
The `$schema` declaration tells validators how to interpret the schema. When keywords from a different dialect are used:
- **Draft 7 validators** will reject or ignore `dependentSchemas`
- **Draft 2020-12 validators** will expect it
- **Ambiguity**: Which dialect should actually be used?

This creates interoperability issues since different validators may handle the mismatch differently.

## Common Dialect Mismatches

### Using Draft 2020-12 keywords in older dialects:
| Keyword | Introduced In | Older Dialects |
|---------|---------------|----------------|
| `dependentSchemas` | Draft 2020-12 | Draft 7, Draft 6, Draft 4 |
| `prefixItems` | Draft 2020-12 | Draft 7, Draft 6, Draft 4 |
| `unevaluatedItems` | Draft 2020-12 | Draft 7, Draft 6, Draft 4 |
| `unevaluatedProperties` | Draft 2020-12 | Draft 7, Draft 6, Draft 4 |

### Using deprecated keywords:
- `dependencies` in Draft 2020-12 (replaced by `dependentSchemas`)

## Implementation Notes
Tools implementing this rule should:
1. Parse the `$schema` value if present
2. Determine which dialect it declares
3. Check for keywords not available in that dialect
4. Report warnings for each incompatible keyword found
5. Default to Draft 2020-12 if `$schema` is absent (OAS 3.1 default)

## Related Test Cases
- `valid-schema-dialect` (PASS): Uses default OAS 3.1 dialect correctly
- `schema-$schema-draft-2020-12` (PASS): Explicitly declares correct dialect
- `schema--draft-2020-12` (PASS): Tests default dialect behavior
