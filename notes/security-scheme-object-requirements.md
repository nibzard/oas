# Security Scheme Object Requirements - OAS 3.1.0

**Spec URL**: https://spec.openapis.org/oas/v3.1.0#security-scheme-object

**Section**: 4.8.27 Security Scheme Object

**Extracted**: 2025-01-05

---

## Overview

The Security Scheme Object defines a security scheme that can be used by the operations. Supported schemes are HTTP authentication, API key (header, cookie, or query parameter), mutual TLS, OAuth2's common flows, and OpenID Connect Discovery.

---

## Candidate Requirements

### 1. Type Field Required

**Spec Anchor**: §4.8.27.1 Fixed Fields (type row)

**Requirement Text**: "The type of the security scheme." [marked as REQUIRED]

**RFC 2119 Keywords**: REQUIRED (indicated by ___REQUIRED___ marking)

**Proposed Rule ID**: `OAS31.SECURITY_SCHEME.MISSING_TYPE`

**Validation Approach**:
- For each Security Scheme Object:
  - Check if `type` field is present
  - FAIL if `type` is missing
  - PASS if `type` is present

**Examples**:
```yaml
# PASS
components:
  securitySchemes:
    api_key:
      type: apiKey
      name: api_key
      in: header

# FAIL - missing type
components:
  securitySchemes:
    api_key:
      name: api_key
      in: header
```

---

### 2. Type Must Be Valid Value

**Spec Anchor**: §4.8.27.1 Fixed Fields (type row, Description column)

**Requirement Text**: "Valid values are `"apiKey"`, `"http"`, `"mutualTLS"`, `"oauth2"`, `"openIdConnect"`."

**RFC 2119 Keywords**: None explicit, but constraint is normative

**Proposed Rule ID**: `OAS31.SECURITY_SCHEME.INVALID_TYPE`

**Validation Approach**:
- For each Security Scheme Object with `type` field:
  - Extract the `type` value
  - Validate it matches one of: `apiKey`, `http`, `mutualTLS`, `oauth2`, `openIdConnect`
  - FAIL if value is not in the allowed set
  - PASS if value is valid

**Examples**:
```yaml
# PASS
components:
  securitySchemes:
    api_key:
      type: apiKey
      name: api_key
      in: header
    basic_auth:
      type: http
      scheme: basic
    mtls:
      type: mutualTLS
    oauth:
      type: oauth2
      flows:
        implicit:
          authorizationUrl: https://example.com/oauth
          scopes: {}
    openid:
      type: openIdConnect
      openIdConnectUrl: https://example.com/.well-known/openid-configuration

# FAIL - invalid type
components:
  securitySchemes:
    custom:
      type: customType  # not in allowed list
    invalid:
      type: bearer      # should be http with scheme: bearer
```

---

### 3. API Key Type Requires Name and In Fields

**Spec Anchor**: §4.8.27.1 Fixed Fields (name and in rows)

**Requirement Text**:
- For `name`: "The name of the header, query or cookie parameter to be used." [marked as REQUIRED for `apiKey`]
- For `in`: "The location of the API key. Valid values are `"query"`, `"header"` or `"cookie"`." [marked as REQUIRED for `apiKey`]

**RFC 2119 Keywords**: REQUIRED (indicated by ___REQUIRED___ marking)

**Proposed Rule ID**: `OAS31.SECURITY_SCHEME.API_KEY_MISSING_FIELDS`

**Validation Approach**:
- For each Security Scheme Object with `type: "apiKey"`:
  - Check if `name` field is present
  - Check if `in` field is present
  - Check if `in` value is one of: `query`, `header`, `cookie`
  - FAIL if `name` is missing
  - FAIL if `in` is missing
  - FAIL if `in` is not a valid value
  - PASS if both fields are present and valid

**Examples**:
```yaml
# PASS
components:
  securitySchemes:
    api_key_header:
      type: apiKey
      name: X-API-Key
      in: header
    api_key_query:
      type: apiKey
      name: api_key
      in: query
    api_key_cookie:
      type: apiKey
      name: session
      in: cookie

# FAIL - missing name
components:
  securitySchemes:
    invalid:
      type: apiKey
      in: header

# FAIL - missing in
components:
  securitySchemes:
    invalid:
      type: apiKey
      name: X-API-Key

# FAIL - invalid in value
components:
  securitySchemes:
    invalid:
      type: apiKey
      name: X-API-Key
      in: path  # not valid for apiKey
```

---

### 4. HTTP Type Requires Scheme Field

**Spec Anchor**: §4.8.27.1 Fixed Fields (scheme row)

**Requirement Text**: "The name of the HTTP Authorization scheme to be used in the Authorization header as defined in [RFC7235] Section 5.1." [marked as REQUIRED for `http`]

**RFC 2119 Keywords**: REQUIRED (indicated by ___REQUIRED___ marking)

**Proposed Rule ID**: `OAS31.SECURITY_SCHEME.HTTP_MISSING_SCHEME`

**Validation Approach**:
- For each Security Scheme Object with `type: "http"`:
  - Check if `scheme` field is present
  - FAIL if `scheme` is missing
  - PASS if `scheme` is present

**Examples**:
```yaml
# PASS
components:
  securitySchemes:
    basic:
      type: http
      scheme: basic
    bearer:
      type: http
      scheme: bearer

# FAIL - missing scheme
components:
  securitySchemes:
    invalid:
      type: http
```

---

### 5. HTTP Scheme Should Use IANA Registered Values

**Spec Anchor**: §4.8.27.1 Fixed Fields (scheme row, Description column)

**Requirement Text**: "The values used SHOULD be registered in the IANA Authentication Scheme registry."

**RFC 2119 Keywords**: SHOULD

**Proposed Rule ID**: `OAS31.SECURITY_SCHEME.HTTP_SCHEME_NOT_IANA_REGISTERED`

**Validation Approach**:
- For each Security Scheme Object with `type: "http"`:
  - Extract the `scheme` value
  - Check if it's in the IANA Authentication Scheme registry (common values: `basic`, `bearer`, `digest`, `hoba`, `mutual`, `negotiate`, `oauth`, `scram`, `vapid`)
  - WARN if value is not a known IANA-registered scheme
  - PASS if value is IANA-registered

**Examples**:
```yaml
# PASS
components:
  securitySchemes:
    basic:
      type: http
      scheme: basic
    bearer:
      type: http
      scheme: bearer

# WARN - not IANA registered (but not invalid)
components:
  securitySchemes:
    custom:
      type: http
      scheme: myCustomScheme  # not in IANA registry
```

---

### 6. OAuth2 Type Requires Flows Field

**Spec Anchor**: §4.8.27.1 Fixed Fields (flows row)

**Requirement Text**: "An object containing configuration information for the flow types supported." [marked as REQUIRED for `oauth2`]

**RFC 2119 Keywords**: REQUIRED (indicated by ___REQUIRED___ marking)

**Proposed Rule ID**: `OAS31.SECURITY_SCHEME.OAUTH2_MISSING_FLOWS`

**Validation Approach**:
- For each Security Scheme Object with `type: "oauth2"`:
  - Check if `flows` field is present
  - FAIL if `flows` is missing
  - PASS if `flows` is present

**Examples**:
```yaml
# PASS
components:
  securitySchemes:
    oauth:
      type: oauth2
      flows:
        implicit:
          authorizationUrl: https://example.com/oauth
          scopes: {}

# FAIL - missing flows
components:
  securitySchemes:
    oauth:
      type: oauth2
```

---

### 7. OAuth2 Flow Objects Must Have Required Fields

**Spec Anchor**: §4.8.29.1 Fixed Fields

**Requirement Text**:
- For `authorizationUrl` (implicit, authorizationCode): "The authorization URL to be used for this flow. This MUST be in the form of a URL." [REQUIRED]
- For `tokenUrl` (password, clientCredentials, authorizationCode): "The token URL to be used for this flow. This MUST be in the form of a URL." [REQUIRED]
- For `scopes`: "The available scopes for the OAuth2 security scheme." [REQUIRED]

**RFC 2119 Keywords**: MUST, REQUIRED

**Proposed Rule ID**: `OAS31.SECURITY_SCHEME.OAUTH2_FLOW_MISSING_REQUIRED`

**Validation Approach**:
- For each OAuth Flow Object within `flows`:
  - If flow is `implicit` or `authorizationCode`: check `authorizationUrl` is present and valid URL
  - If flow is `password`, `clientCredentials`, or `authorizationCode`: check `tokenUrl` is present and valid URL
  - Check `scopes` field is present and is a map
  - FAIL if required field is missing or URL is invalid
  - PASS if all required fields are present and valid

**Examples**:
```yaml
# PASS
components:
  securitySchemes:
    oauth:
      type: oauth2
      flows:
        implicit:
          authorizationUrl: https://example.com/oauth/authorize
          scopes:
            read: Read access
        authorizationCode:
          authorizationUrl: https://example.com/oauth/authorize
          tokenUrl: https://example.com/oauth/token
          scopes:
            read: Read access
        clientCredentials:
          tokenUrl: https://example.com/oauth/token
          scopes:
            write: Write access
        password:
          tokenUrl: https://example.com/oauth/token
          scopes:
            admin: Admin access

# FAIL - implicit missing authorizationUrl
components:
  securitySchemes:
    oauth:
      type: oauth2
      flows:
        implicit:
          scopes: {}

# FAIL - authorizationCode missing tokenUrl
components:
  securitySchemes:
    oauth:
      type: oauth2
      flows:
        authorizationCode:
          authorizationUrl: https://example.com/oauth/authorize
          scopes: {}
```

---

### 8. OAuth2 URLs Must Be Valid URLs

**Spec Anchor**: §4.8.29.1 Fixed Fields

**Requirement Text**:
- "The authorization URL to be used for this flow. This MUST be in the form of a URL."
- "The token URL to be used for this flow. This MUST be in the form of a URL."
- "The URL to be used for obtaining refresh tokens. This MUST be in the form of a URL."

**RFC 2119 Keywords**: MUST

**Proposed Rule ID**: `OAS31.SECURITY_SCHEME.OAUTH2_INVALID_URL`

**Validation Approach**:
- For each OAuth Flow Object:
  - Extract `authorizationUrl`, `tokenUrl`, and `refreshUrl` (if present)
  - Validate each is a valid URL format per RFC 3986
  - FAIL if any URL is invalid
  - PASS if all URLs are valid

**Examples**:
```yaml
# PASS
components:
  securitySchemes:
    oauth:
      type: oauth2
      flows:
        implicit:
          authorizationUrl: https://example.com/oauth/authorize
          scopes: {}

# FAIL - invalid URL
components:
  securitySchemes:
    oauth:
      type: oauth2
      flows:
        implicit:
          authorizationUrl: not-a-url
          scopes: {}
```

---

### 9. OpenID Connect Type Requires openIdConnectUrl Field

**Spec Anchor**: §4.8.27.1 Fixed Fields (openIdConnectUrl row)

**Requirement Text**: "OpenId Connect URL to discover OAuth2 configuration values. This MUST be in the form of a URL." [marked as REQUIRED for `openIdConnect`]

**RFC 2119 Keywords**: MUST, REQUIRED

**Proposed Rule ID**: `OAS31.SECURITY_SCHEME.OPENID_MISSING_URL`

**Validation Approach**:
- For each Security Scheme Object with `type: "openIdConnect"`:
  - Check if `openIdConnectUrl` field is present
  - Validate it's a valid URL format per RFC 3986
  - FAIL if `openIdConnectUrl` is missing
  - FAIL if `openIdConnectUrl` is not a valid URL
  - PASS if field is present and valid

**Examples**:
```yaml
# PASS
components:
  securitySchemes:
    openid:
      type: openIdConnect
      openIdConnectUrl: https://example.com/.well-known/openid-configuration

# FAIL - missing openIdConnectUrl
components:
  securitySchemes:
    openid:
      type: openIdConnect

# FAIL - invalid URL
components:
  securitySchemes:
    openid:
      type: openIdConnect
      openIdConnectUrl: not-a-url
```

---

### 10. Security Scheme Field Applicability

**Spec Anchor**: §4.8.27.1 Fixed Fields (Applies To column)

**Requirement Text**: Fields have specific applicability based on the `type` value. Using fields outside their applicability is undefined/invalid.

**RFC 2119 Keywords**: Implied by table structure

**Proposed Rule ID**: `OAS31.SECURITY_SCHEME.FIELD_NOT_APPLICABLE`

**Validation Approach**:
- For each Security Scheme Object:
  - Based on `type` value, check field applicability:
    - `apiKey`: allows `name`, `in`
    - `http`: allows `scheme`, `bearerFormat`
    - `oauth2`: allows `flows`
    - `openIdConnect`: allows `openIdConnectUrl`
    - `mutualTLS`: no additional required fields
  - WARN if fields are used that don't apply to the type
  - PASS if all fields are applicable

**Examples**:
```yaml
# PASS
components:
  securitySchemes:
    api_key:
      type: apiKey
      name: X-API-Key
      in: header
    http_basic:
      type: http
      scheme: basic
    http_bearer:
      type: http
      scheme: bearer
      bearerFormat: JWT

# WARN - bearerFormat not applicable to apiKey
components:
  securitySchemes:
    invalid:
      type: apiKey
      name: X-API-Key
      in: header
      bearerFormat: JWT  # not applicable to apiKey type

# WARN - name not applicable to oauth2
components:
  securitySchemes:
    invalid:
      type: oauth2
      name: myAuth  # not applicable to oauth2
      flows:
        implicit:
          authorizationUrl: https://example.com/oauth
          scopes: {}
```

---

## Non-Normative Notes (Informational)

### Supported Security Schemes

**Spec Anchor**: §4.8.27 (introductory paragraph)

**Text**: "Supported schemes are HTTP authentication, an API key (either as a header, a cookie parameter or as a query parameter), mutual TLS (use of a client certificate), OAuth2's common flows (implicit, password, client credentials and authorization code) as defined in [RFC6749], and OpenID Connect Discovery."

**Notes**: This lists all supported security scheme types. Each type has different required fields.

---

### Bearer Format Hint

**Spec Anchor**: §4.8.27.1 Fixed Fields (bearerFormat row)

**Text**: "A hint to the client to identify how the bearer token is formatted. Bearer tokens are usually generated by an authorization server, so this information is primarily for documentation purposes."

**Notes**: The `bearerFormat` field is purely informational/documentation. No validation rule needed.

---

### OAuth2 Implicit Flow Deprecation Notice

**Spec Anchor**: §4.8.27 (introductory paragraph)

**Text**: "Please note that as of 2020, the implicit flow is about to be deprecated by OAuth 2.0 Security Best Current Practice. Recommended for most use case is Authorization Code Grant flow with PKCE."

**Notes**: This is informational guidance. Implicit flow is still valid in OAS 3.1, but deprecated by OAuth 2.0 BCP. May warrant a WARNING, not an ERROR.

---

### OAuth2 Scopes Map May Be Empty

**Spec Anchor**: §4.8.29.1 Fixed Fields (scopes row)

**Text**: "The map MAY be empty."

**Notes**: An empty scopes map `{}` is valid for OAuth2 flows.

---

### Specification Extensions

**Spec Anchor**: §4.8.27.1: "This object MAY be extended with Specification Extensions."

**Reference**: §4.9 Specification Extensions

**Pattern**: Fields prefixed with `x-` allow extensions to the OpenAPI Schema.

**Notes**: Extensions are allowed on Security Scheme Object. No validation rule needed for this.

---

## Implementation Notes

### Type-Specific Field Requirements

| Type | Required Fields | Optional Fields |
|------|----------------|-----------------|
| `apiKey` | `type`, `name`, `in` | `description` |
| `http` | `type`, `scheme` | `description`, `bearerFormat` |
| `mutualTLS` | `type` | `description` |
| `oauth2` | `type`, `flows` | `description` |
| `openIdConnect` | `type`, `openIdConnectUrl` | `description` |

### API Key Location Values

For `type: "apiKey"`, the `in` field must be one of:
- `query` - API key sent as query parameter
- `header` - API key sent as HTTP header
- `cookie` - API key sent as cookie

### HTTP Scheme Common Values

Common values for `scheme` field when `type: "http"`:
- `basic` - HTTP Basic Authentication (RFC 7617)
- `bearer` - HTTP Bearer Authentication (RFC 6750)
- `digest` - HTTP Digest Authentication (RFC 7616)
- `hoba` - HTTP Origin-Bound Authentication (RFC 7486)
- `mutual` - Mutual TLS (RFC 8120)
- `negotiate` - SPNEGO (RFC 4559)
- `oauth` - OAuth 1.0 (RFC 5849)

### OAuth2 Flow Types

The `flows` object can contain these flow types:
- `implicit` - OAuth 2.0 Implicit Flow
- `password` - OAuth 2.0 Resource Owner Password Credentials
- `clientCredentials` - OAuth 2.0 Client Credentials
- `authorizationCode` - OAuth 2.0 Authorization Code

Each flow type has different required fields.

### OAuth2 Scopes

The `scopes` field is a map of scope name to description:
```yaml
scopes:
  read:pets: Read access to pets
  write:pets: Write access to pets
```

The map MAY be empty: `scopes: {}`

### URL Validation

All URL fields (`authorizationUrl`, `tokenUrl`, `refreshUrl`, `openIdConnectUrl`) should be validated as:
- Must be a valid URL per RFC 3986
- Should use HTTPS (OAuth2 standard requires TLS)
- Tooling MAY warn if HTTP is used instead of HTTPS

---

## Test Cases to Implement

### PASS Cases
1. API key in header with all required fields
2. API key in query parameter
3. API key in cookie
4. HTTP Basic authentication
5. HTTP Bearer authentication with bearerFormat
6. HTTP with custom scheme (warning but not error)
7. Mutual TLS (type only)
8. OAuth2 implicit flow with all required fields
9. OAuth2 authorization code flow
10. OAuth2 client credentials flow
11. OAuth2 password flow
12. OAuth2 with multiple flows
13. OAuth2 with empty scopes
14. OpenID Connect with valid URL
15. Security scheme with description field
16. Security scheme with specification extensions (x- prefix)

### FAIL Cases
1. Missing `type` field
2. Invalid `type` value
3. API key missing `name` field
4. API key missing `in` field
5. API key with invalid `in` value (not query/header/cookie)
6. HTTP scheme missing `scheme` field
7. OAuth2 missing `flows` field
8. OAuth2 implicit flow missing `authorizationUrl`
9. OAuth2 authorization code missing `tokenUrl`
10. OAuth2 flow missing `scopes`
11. OpenID Connect missing `openIdConnectUrl`
12. OpenID Connect with invalid URL format
13. OAuth2 flow with invalid URL format

### WARN Cases
1. HTTP scheme not in IANA registry
2. OAuth2 flow using HTTP instead of HTTPS
3. Using deprecated implicit flow
4. Using fields not applicable to the security scheme type
5. OAuth2 URL using HTTP instead of HTTPS

---

## Open Questions

1. **Custom HTTP Schemes**: Should non-IANA registered HTTP schemes be a WARNING or ERROR? The spec says "SHOULD be registered" which suggests WARNING.

2. **HTTP vs HTTPS URLs**: Should OAuth2/OpenIDConnect URLs using HTTP be an ERROR or WARNING? The spec says "The OAuth2 standard requires the use of TLS" which suggests ERROR, but for test environments HTTP might be intentional.

3. **Empty Scopes**: Are empty scopes `{}` always valid, or should there be at least one scope for production use? The spec explicitly says "The map MAY be empty" so it's valid.

4. **Multiple OAuth Flows**: Can the same security scheme define multiple flows (e.g., both implicit and authorizationCode)? The spec allows this, but is it a good practice?

5. **Security Scheme Names**: Are there any restrictions on the names used for security schemes in the `components.securitySchemes` map? They follow the component naming rules (`^[a-zA-Z0-9.\-_]+$`).

---

## Related Rules

- `OAS31.COMPONENTS.INVALID_KEY_FORMAT` - Security scheme keys must follow component naming rules
- `OAS31.COMPONENTS.DUPLICATE_KEY` - Security scheme keys must be unique
- `OAS31.SECURITY_REQUIREMENT.INVALID_SCHEME` - Security requirement must reference valid security scheme
- `OAS31.SECURITY_REQUIREMENT.INVALID_SCOPE` - OAuth scopes must be defined in the scheme

---

## References

- **Spec Section**: https://spec.openapis.org/oas/v3.1.0#security-scheme-object
- **Related Sections**:
  - §4.8.27.1 Fixed Fields: Security scheme fields table
  - §4.8.28 OAuth Flows Object: OAuth flows configuration
  - §4.8.29 OAuth Flow Object: Individual flow configuration
  - §4.8.30 Security Requirement Object: How security schemes are applied
  - §4.9 Specification Extensions: Extension syntax
  - RFC 6749: OAuth 2.0 Authorization Framework
  - RFC 7235: HTTP Authentication
  - IANA Authentication Scheme Registry: https://www.iana.org/assignments/http-authschemes/http-authschemes.xhtml

---

**Status**: Ready for conversion to rule catalog entries
