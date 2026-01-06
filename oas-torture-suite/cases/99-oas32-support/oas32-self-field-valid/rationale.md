# oas32-self-field-valid

Tests valid $self field in OAS 3.2.

## Rationale

OAS 3.2 introduces the `$self` field to the OpenAPI Object, which provides
the self-assigned URI of the document. This test verifies:
1. The $self field is accepted (new in OAS 3.2)
2. Valid URI values are accepted

## Tags

- oas32
- structure
