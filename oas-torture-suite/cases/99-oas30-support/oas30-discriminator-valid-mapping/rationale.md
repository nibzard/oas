# Valid Discriminator With Mapping

## Purpose
Validates that Discriminator Objects can contain valid mappings to schema names.

## Specification Reference
OpenAPI 3.0 Specification Section Discriminator Object:
> Discriminator mapping must reference valid schema names from the oneOf/anyOf list.

## Test Case
This test case provides an OAS 0.0 document with a Discriminator Object containing a valid mapping that references schema names (Cat, Dog) from the oneOf options.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.DISCRIMINATOR.INVALID_MAPPING errors.

## Related Test Cases
- FAIL case would test mappings to non-existent schema names
