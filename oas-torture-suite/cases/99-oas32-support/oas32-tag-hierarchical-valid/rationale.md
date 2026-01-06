# oas32-tag-hierarchical-valid

Tests valid hierarchical tags in OAS 3.2.

## Rationale

OAS 3.2 introduces hierarchical tags through the `parent` field. This test verifies:
1. The parent field is accepted (new in OAS 3.2)
2. Tags can reference other tags as parents
3. The kind field is accepted (also new in OAS 3.2)

## Tags

- oas32
- tags
