# oas32-tag-parent-not-found

Tests that tag parent references must exist.

## Rationale

OAS 3.2 requires that if a Tag Object specifies a `parent` field, the named tag
MUST exist in the API description. This test verifies that the validator catches
references to non-existent parent tags.

## Expected Error

OAS32.TAG.PARENT_NOT_FOUND at /tags/0

## Tags

- oas32
- tags
