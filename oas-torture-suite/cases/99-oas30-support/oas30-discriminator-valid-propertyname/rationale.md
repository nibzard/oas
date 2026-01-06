# Valid Discriminator With PropertyName

## Purpose
Validates that Discriminator Objects with propertyName fields are accepted.

## Specification Reference
OpenAPI 3.0 Specification Section Discriminator Object:
> When using discriminator, the propertyName field is REQUIRED and MUST identify the discriminator property.

## Test Case
This test case provides an OAS 3.0 document with a Discriminator Object containing a valid propertyName field (petType) used for polymorphic schema resolution with oneOf.

## Expected Behavior
Validators MUST accept this document without reporting OAS30.DISCRIMINATOR.MISSING_PROPERTY_NAME errors.

## Related Test Cases
- FAIL case would test missing propertyName field
