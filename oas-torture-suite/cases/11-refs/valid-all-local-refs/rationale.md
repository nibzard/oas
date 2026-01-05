# All Local $refs (No Network Required)

## Purpose
Validates that an OAS document with multiple local $refs passes validation without requiring any network access. This demonstrates that all references resolve within the same document using JSON Pointer fragments.

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.20 (Reference Object):
> This object cannot contain additional properties and the properties it does contain MUST follow the described format. A Reference Object is simple: it has a single property `$ref` - a string URI reference to the location of the JSON being referenced.

OpenAPI 3.1 Specification Section 10.1.3 (URI Resolution):
> URI references are resolved against the base URI of the document. For local references, this is the document itself using JSON Pointer fragment identifiers.

## Test Case
This test case provides an OAS document with **multiple local $refs** across different components:

### $ref Locations:
1. **Response schemas**: `#/components/schemas/UserList`, `#/components/schemas/User`, `#/components/schemas/UserCreate`
2. **Request body schemas**: `#/components/schemas/UserCreate`
3. **Schema-to-schema references**:
   - `User` schema references `UserId` schema
   - `UserList` schema references `User` schema via `items`
4. **Parameter references**: `#/components/parameters/UserId`
5. **Response references**: `#/components/responses/NotFound`
6. **Parameter schema references**: `UserId` parameter references `#/components/schemas/UserId`

### Document Structure:
- `GET /users` → returns `UserList` (array of `User`)
- `POST /users` → accepts `UserCreate`, returns `User`
- `GET /users/{userId}` → uses `UserId` parameter, returns `User` or `NotFound`
- `User` schema → references reusable `UserId` schema
- `UserList` schema → references `User` schema via `items`

All references use JSON Pointer fragment identifiers (`#/components/...`) and resolve within the same document.

## Expected Behavior
Validators MUST accept this document as valid with outcome PASS. All local $refs must successfully resolve to their target nodes within the same document. No network access should be required to validate this document.

## Key Validation Points
1. **Schema-to-schema refs**: `User` → `UserId` demonstrates reusable schema fragments
2. **Array items ref**: `UserList.items` → `User` demonstrates common pattern for array types
3. **Parameter refs**: Demonstrates reusable parameter definitions
4. **Response refs**: Demonstrates reusable response definitions
5. **Cross-component refs**: Parameters reference schemas, demonstrating inter-component references

## Notes
- Local references use JSON Pointer (RFC 6901) fragment identifiers
- The `~1` character sequence encodes `/` in JSON Pointer paths
- The `~0` character sequence encodes `~` in JSON Pointer paths
- All references in this document are **intra-document** (no remote URIs)
- This test validates the "offline-by-default" design principle
- Reference Objects in OAS 3.1 cannot contain additional properties alongside `$ref`

## Related Test Cases
- `valid-local-ref` (PASS): Single local $ref into components
- `valid-ref-only` (PASS): $ref as only field in Reference Object
- `ref-remote-fetch` (FAIL): Tests remote $ref policy rejection
