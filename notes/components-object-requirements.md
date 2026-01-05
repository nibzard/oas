# Components Object Requirements - OAS 3.1.0

**Spec URL**: https://spec.openapis.org/oas/v3.1.0#components-object

**Section**: 4.8.7 Components Object

**Extracted**: 2025-01-05

---

## Overview

The Components Object holds a set of reusable objects for different aspects of the OAS. All objects defined within the components object will have no effect on the API unless they are explicitly referenced from properties outside the components object.

---

## Candidate Requirements

### 1. Component Keys Naming Convention

**Spec Anchor**: §4.8.7.1 Fixed Fields (last paragraph)

**Requirement Text**: "All the fixed fields declared above are objects that MUST use keys that match the regular expression: `^[a-zA-Z0-9\\.\\-_]+$`."

**RFC 2119 Keywords**: MUST

**Proposed Rule ID**: `OAS31.COMPONENTS.INVALID_KEY_FORMAT`

**Validation Approach**:
- For each component field (schemas, responses, parameters, examples, requestBodies, headers, securitySchemes, links, callbacks, pathItems):
  - Extract all keys from the map
  - Validate each key against regex pattern: `^[a-zA-Z0-9.\-_]+$`
  - FAIL if any key contains characters outside the allowed set (alphanumeric, period, hyphen, underscore)
  - PASS if all keys match the pattern

**Examples**:
```yaml
# PASS
components:
  schemas:
    User:              # valid
    User_1:            # valid
    User_Name:         # valid
    user-name:         # valid
    my.org.User:       # valid

# FAIL
components:
  schemas:
    User/Profile:      # invalid: contains slash
    User Name:         # invalid: contains space
    user@profile:      # invalid: contains @
    user$profile:      # invalid: contains $
```

---

### 2. Component Keys Must Be Unique (Implied)

**Spec Anchor**: §4.2 Format (second paragraph): "Patterned fields MUST have unique names within the containing object."

**Requirement Text**: Patterned fields (which includes all component map fields) MUST have unique keys within their containing object.

**RFC 2119 Keywords**: MUST

**Proposed Rule ID**: `OAS31.COMPONENTS.DUPLICATE_KEY`

**Validation Approach**:
- For each component field (schemas, responses, parameters, etc.):
  - Extract all keys from the map
  - Check for duplicate keys (case-sensitive per §4.2: "All field names in the specification are case sensitive")
  - FAIL if duplicate keys found
  - PASS if all keys are unique

**Examples**:
```yaml
# FAIL - duplicate key
components:
  schemas:
    User: ...
    user: ...  # different case, still a duplicate

# PASS
components:
  schemas:
    User: ...
    Profile: ...
```

---

## Non-Normative Notes (Informational)

### Component Reference Behavior

**Spec Anchor**: §4.8.7 (introductory paragraph)

**Text**: "All objects defined within the components object will have no effect on the API unless they are explicitly referenced from properties outside the components object."

**Notes**: This is informational guidance, not a normative requirement. Unused components are allowed but have no effect.

---

### Component Field Types

**Spec Anchor**: §4.8.7.1 Fixed Fields

**Component Object Value Types**:
- `schemas`: Map[string, Schema Object]
- `responses`: Map[string, Response Object | Reference Object]
- `parameters`: Map[string, Parameter Object | Reference Object]
- `examples`: Map[string, Example Object | Reference Object]
- `requestBodies`: Map[string, Request Body Object | Reference Object]
- `headers`: Map[string, Header Object | Reference Object]
- `securitySchemes`: Map[string, Security Scheme Object | Reference Object]
- `links`: Map[string, Link Object | Reference Object]
- `callbacks`: Map[string, Callback Object | Reference Object]
- `pathItems`: Map[string, Path Item Object | Reference Object]

**Notes**: All component fields are optional. The spec does not require any component field to be present.

---

### Specification Extensions

**Spec Anchor**: §4.8.7.1: "This object MAY be extended with Specification Extensions."

**Reference**: §4.9 Specification Extensions

**Pattern**: Fields prefixed with `x-` allow extensions to the OpenAPI Schema.

**Notes**: Extensions are allowed on Components Object. No validation rule needed for this.

---

## Implementation Notes

### Regex Pattern Details

The pattern `^[a-zA-Z0-9\\.\\-_]+$` allows:
- Uppercase letters (A-Z)
- Lowercase letters (a-z)
- Digits (0-9)
- Period (.)
- Hyphen (-)
- Underscore (_)

The pattern requires at least one character (no empty keys).

### Case Sensitivity

Per §4.2: "All field names in the specification are case sensitive."

This means:
- `User` and `user` are different keys
- `MyComponent` and `mycomponent` are different keys
- Uniqueness validation must be case-sensitive

### Allowed Field Names (from spec examples)

The spec provides these examples of valid component keys:
- `User`
- `User_1`
- `User_Name`
- `user-name`
- `my.org.User`

Note: The period (`.`) is allowed, which enables namespaced/qualified naming conventions.

---

## Test Cases to Implement

### PASS Cases
1. Component key with only letters: `UserProfile`
2. Component key with letters and numbers: `User123`
3. Component key with underscore: `user_profile`
4. Component key with hyphen: `user-profile`
5. Component key with period: `my.org.User`
6. Component key with mixed allowed chars: `User_1-Name.org`
7. Empty components object: `components: {}`
8. Components with only some fields populated
9. Multiple components with unique keys

### FAIL Cases
1. Component key with space: `User Profile`
2. Component key with slash: `User/Profile`
3. Component key with backslash: `User\Profile`
4. Component key with at-sign: `user@profile`
5. Component key with dollar sign: `user$profile`
6. Component key with hash: `user#profile`
7. Component key with question mark: `user?profile`
8. Component key with asterisk: `user*profile`
9. Component key with plus: `user+profile`
10. Component key with equals: `user=profile`
11. Component key with brackets: `user[profile]`
12. Component key with braces: `user{profile}`
13. Component key with angle brackets: `user<profile>`
14. Component key with pipe: `user|profile`
15. Component key with colon: `user:profile`
16. Component key with semicolon: `user;profile`
17. Component key with comma: `user,profile`
18. Component key with quotes: `user'profile` or `user"profile`
19. Empty string key (if YAML allows)
20. Duplicate keys in same component field (case-sensitive)

---

## Open Questions

1. **Unicode Keys**: Should component keys support Unicode characters beyond ASCII? The spec explicitly lists the regex pattern which only allows ASCII alphanumeric plus `.-_`. This suggests Unicode is NOT allowed for component keys.

2. **Empty Components**: Is an empty components object valid? The spec says "Holds a set of reusable objects" but doesn't require any to be present. Other sections (e.g., §4.10 Security Filtering) suggest objects MAY be empty. Likely valid.

3. **Cross-Field Uniqueness**: Do component keys need to be unique across different component fields? E.g., can we have both `components/schemas/User` and `components/parameters/User`? The spec doesn't explicitly forbid this, so it should be allowed.

---

## Related Rules

- `OAS31.REF.CYCLE_DETECTED` - Component references must not form cycles
- `OAS31.REF.UNRESOLVABLE` - Component references must resolve to valid targets
- `OAS31.STRUCT.MISSING_REQUIRED_FIELD` - For component objects themselves (not the Components Object)

---

## References

- **Spec Section**: https://spec.openapis.org/oas/v3.1.0#components-object
- **Related Sections**:
  - §4.8.7.1 Fixed Fields: Table of component fields
  - §4.2 Format: Case sensitivity and patterned fields
  - §4.9 Specification Extensions: Extension syntax
  - §4.8.23 Reference Object: How components are referenced

---

**Status**: Ready for conversion to rule catalog entries
