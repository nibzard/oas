# oas32-tag-circular-parent

Tests that tag parent references must not create circular chains.

## Rationale

OAS 3.2 specifies that Tag Object `parent` references MUST NOT create circular
reference chains. A tag cannot be its own ancestor.

## Expected Error

OAS32.TAG.CIRCULAR_PARENT_REFERENCE

## Tags

- oas32
- tags
