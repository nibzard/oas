# Components Object - Invalid Key Format

## Purpose
Validates that all keys within Components Object maps conform to the required regex pattern `^[a-zA-Z0-9.\-_]+$`.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.16 (Components Object):
> The name of the property is the name of the component being referenced. The name MUST match the regular expression `^[a-zA-Z0-9.\-_]+$`.

This requirement applies to all fixed fields within the Components Object:
- schemas
- responses
- parameters
- examples
- requestBodies
- headers
- securitySchemes
- links
- callbacks
- pathItems

## Test Case
This test case provides an OAS document with a Components Object containing a schema key with an invalid format. The key `'Invalid Schema'` contains a space character, which violates the required pattern `^[a-zA-Z0-9.\-_]+$`.

The document includes:
- A valid schema key `UserSchema` (conforms to pattern)
- An invalid schema key `'Invalid Schema'` with a space character

## Expected Behavior
Validators MUST report an error with rule ID `OAS31.COMPONENTS.INVALID_KEY_FORMAT` when any component map key contains characters outside the allowed set (alphanumeric, dot, hyphen, underscore).

The error should be reported at the JSON Pointer location of the invalid key within the Components Object (e.g., `#/components/schemas/Invalid%20Schema`).

## Related Test Cases
- (Future PASS case): Components Object with all valid keys conforming to the pattern
- (Future FAIL case): Components Object with key starting with a number (if that's also invalid per spec)
