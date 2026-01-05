# OAS 3.1 Validation Rules Quick Reference

## Overview

### Rules Implemented: 11 total

This document provides a quick reference for all OAS 3.1 validation rules implemented in oas-verify.

## Reference Object Rules

### Rules Implemented: 4 total

| Rule ID | Description | Severity |
|---------|-------------|----------|
| OAS31.REF.MISSING_REF_FIELD | Reference Object must contain a $ref field | ERROR |
| OAS31.REF.CYCLE_DETECTED | $ref cycles must be detected and reported | ERROR |
| OAS31.REF.LOCAL_NOT_FOUND | Local $ref JSON Pointer must resolve to an existing node | ERROR |
| OAS31.REF.SIBLING_NOT_ALLOWED | Reference Object MUST NOT contain sibling fields besides $ref, summary, and description | ERROR |

### Test Case Coverage

### Reference Rules
- `ref-missing-dollar-ref` (FAIL) - Reference Object missing $ref field
- `valid-ref-only` (PASS) - Reference Object with only $ref field
- `ref-not-found` (FAIL) - Local $ref does not resolve
- `valid-local-ref` (PASS) - Valid local $ref
- `ref-cycle` (FAIL) - Circular reference detected
- `valid-self-referencing-schema` (PASS) - Self-referencing schema (not a cycle)
- `valid-all-local-refs` (PASS) - Multiple valid local $refs
- `ref-with-sibling-fields` (FAIL) - Reference Object with illegal sibling fields

### Code Locations

### Rule Implementations
- File: `/home/niko/oas/oas-verify/src/rules/mod.rs`
- Module: `ref_rules` (lines 1196-1550)

### Unit Tests
- File: `/home/niko/oas/oas-verify/src/rules/mod.rs`
- Module: `tests` (lines 2674-3291)
- Test count: 10 tests

## Components and Security Scheme Rules

### Rules Implemented: 7 total

| Rule ID | Description | Severity |
|---------|-------------|----------|
| OAS31.COMPONENTS.INVALID_KEY_FORMAT | Component keys must match `^[a-zA-Z0-9._-]+$` | ERROR |
| OAS31.SEC.APIKEY_MISSING_NAME | apiKey security scheme must have `name` field | ERROR |
| OAS31.SEC.APIKEY_MISSING_IN | apiKey security scheme must have `in` field | ERROR |
| OAS31.SEC.HTTP_SCHEME_REQUIRED | HTTP security scheme must have `scheme` field | ERROR |
| OAS31.SEC.OAUTH_FLOWS_REQUIRED | OAuth2 security scheme must have `flows` field | ERROR |
| OAS31.SEC.OPENID_URL_REQUIRED | openIdConnect security scheme must have `openIdConnectUrl` field | ERROR |
| OAS31.OPERATION.RESPONSES_REQUIRED | Operation Object must have `responses` field | ERROR |
| OAS31.OPERATION.DUPLICATE_OPERATION_ID | Operation ID MUST be unique across all operations | ERROR |
| OAS31.RESPONSE.DESCRIPTION_REQUIRED | Response Object must have `description` field | ERROR |
| OAS31.PARAMETER.NAME_REQUIRED | Parameter Object must have `name` field | ERROR |
| OAS31.PARAMETER.IN_REQUIRED | Parameter Object must have `in` field | ERROR |
| OAS31.PARAMETER.IN_ALLOWED_VALUES | Parameter `in` must be one of: query, header, path, cookie | ERROR |
| OAS31.REQUEST_BODY.CONTENT_REQUIRED | RequestBody Object must have `content` field | ERROR |
| OAS31.MEDIA_TYPE.SCHEMA_INVALID_TYPE | MediaType schema must be valid type if present | ERROR |

## Test Case Coverage

### Reference Rules
- `ref-missing-dollar-ref` (FAIL) - Reference Object missing $ref field
- `valid-ref-only` (PASS) - Reference Object with only $ref field
- `ref-not-found` (FAIL) - Local $ref does not resolve
- `valid-local-ref` (PASS) - Valid local $ref
- `ref-cycle` (FAIL) - Circular reference detected
- `valid-self-referencing-schema` (PASS) - Self-referencing schema (not a cycle)
- `valid-all-local-refs` (PASS) - Multiple valid local $refs
- `ref-with-sibling-fields` (FAIL) - Reference Object with illegal sibling fields

### Components Rules
- `components-invalid-key` (FAIL) - Invalid characters in keys
- `valid-components-objects` (PASS) - All keys valid

### Security Scheme Rules
- `apikey-missing-name` (FAIL) - Missing name field
- `valid-apikey` (PASS) - All required fields present
- `http-bearer-no-scheme` (FAIL) - Missing scheme field
- `http-no-scheme` (FAIL) - Missing scheme field
- `valid-http` (PASS) - All required fields present
- `oauth2-no-flows` (FAIL) - Missing flows field
- `valid-oauth2` (PASS) - All required fields present
- `openid-connect-missing-url` (FAIL) - Missing openIdConnectUrl field
- `valid-openid-connect` (PASS) - All required fields present

## Code Locations

### Rule Implementations
- File: `/home/niko/oas/oas-verify/src/rules/mod.rs`
- Module: `ref_rules` (lines 1196-1550)
- Module: `components_rules` (lines 1552-1608)
- Module: `security_scheme_rules` (lines 1610-1785)
- Module: `operation_rules` (lines 1787-2008)
- Module: `response_rules` (lines 2010-2115)
- Module: `parameter_rules` (lines 2117-2350)
- Module: `request_body_rules` (lines 2352-2451)
- Module: `media_type_rules` (lines 2453-2602)

### Unit Tests
- File: `/home/niko/oas/oas-verify/src/rules/mod.rs`
- Module: `tests` (lines 2620-3291)
- Test count: 58 tests

### Integration Tests
- File: `/home/niko/oas/oas-verify/tests/torture_suite_integration.rs`
- Test count: 11 tests

## Usage Examples

### Validate a Document
```rust
use oas_verify::rules::RuleRegistry;
use serde_json::Value;

let doc: Value = serde_json::from_str(openapi_yaml)?;
let registry = RuleRegistry::new_oas31();
let issues = registry.validate(&doc);

for issue in issues {
    println!("{}: {} at {}",
        issue.rule_id,
        issue.message,
        issue.json_pointer
    );
}
```

### Expected Output Examples

#### Component Key Format Error
```json
{
  "rule_id": "OAS31.COMPONENTS.INVALID_KEY_FORMAT",
  "json_pointer": "#/components/schemas/Invalid%20Schema",
  "level": "ERROR",
  "message": "Component key 'Invalid Schema' must match pattern ^[a-zA-Z0-9._-]+$"
}
```

#### API Key Missing Name Error
```json
{
  "rule_id": "OAS31.SEC.APIKEY_MISSING_NAME",
  "json_pointer": "#/components/securitySchemes/ApiKeyAuth",
  "level": "ERROR",
  "message": "Security scheme with type 'apiKey' must include required field 'name'"
}
```

#### HTTP Scheme Required Error
```json
{
  "rule_id": "OAS31.SEC.HTTP_SCHEME_REQUIRED",
  "json_pointer": "#/components/securitySchemes/BasicAuth",
  "level": "ERROR",
  "message": "Security scheme with type 'http' must include required field 'scheme'"
}
```

#### OAuth2 Flows Required Error
```json
{
  "rule_id": "OAS31.SEC.OAUTH_FLOWS_REQUIRED",
  "json_pointer": "#/components/securitySchemes/OAuth2Auth",
  "level": "ERROR",
  "message": "Security scheme with type 'oauth2' must include required field 'flows'"
}
```

#### OpenID URL Required Error
```json
{
  "rule_id": "OAS31.SEC.OPENID_URL_REQUIRED",
  "json_pointer": "#/components/securitySchemes/OpenIDConnectAuth",
  "level": "ERROR",
  "message": "Security scheme with type 'openIdConnect' must include required field 'openIdConnectUrl'"
}
```

#### Reference Object Sibling Not Allowed Error
```json
{
  "rule_id": "OAS31.REF.SIBLING_NOT_ALLOWED",
  "json_pointer": "#/paths/~1users/get/responses/200/content/application~1json/schema",
  "level": "ERROR",
  "message": "Reference Object has illegal sibling field(s): 'type'. Only 'summary' and 'description' are allowed alongside $ref"
}
```

#### Reference Object Missing $ref Error
```json
{
  "rule_id": "OAS31.REF.MISSING_REF_FIELD",
  "json_pointer": "#/paths/~1users/get/responses/200/content/application~1json/schema",
  "level": "ERROR",
  "message": "Schema object should use $ref to reference a component schema instead of inline definition"
}
```

## Running Tests

### All Unit Tests
```bash
cargo test
```

### Specific Rule Tests
```bash
# Reference rules
cargo test test_ref_missing_ref_field
cargo test test_ref_sibling_not_allowed_type
cargo test test_ref_sibling_allowed_summary
cargo test test_ref_sibling_allowed_description
cargo test test_ref_local_not_found
cargo test test_ref_cycle_detected

# Components rules
cargo test test_components_invalid_key_format
cargo test test_components_valid_key_format

# API Key rules
cargo test test_apikey_missing_name
cargo test test_apikey_missing_in
cargo test test_valid_apikey

# HTTP rules
cargo test test_http_missing_scheme
cargo test test_valid_http_schemes

# OAuth2 rules
cargo test test_oauth2_missing_flows
cargo test test_valid_oauth2

# OpenID Connect rules
cargo test test_openid_connect_missing_url
cargo test test_valid_openid_connect
```

### Integration Tests
```bash
cargo test --test torture_suite_integration
```

## Dependencies

### Required
- `regex = "1.10"` - For component key pattern validation

## Notes

1. **Component Key Pattern**: The regex `^[a-zA-Z0-9._-]+$` allows:
   - Alphanumeric characters (a-z, A-Z, 0-9)
   - Dots (.)
   - Dashes (-)
   - Underscores (_)
   - Rejects spaces, special characters (@, #, $, etc.)

2. **Security Scheme Types**: Each rule only applies to its specific type:
   - APIKEY rules only check schemes with `type: apiKey`
   - HTTP rules only check schemes with `type: http`
   - OAuth2 rules only check schemes with `type: oauth2`
   - OpenID Connect rules only check schemes with `type: openIdConnect`

3. **JSON Pointer Escaping**: Special characters in keys are properly escaped:
   - `~` becomes `~0`
   - `/` becomes `~1`
   - Space becomes `%20` (URL encoding in JSON Pointer)

4. **Reference Object Siblings**: Per OpenAPI 3.1 spec section 4.8.23:
   - Only `$ref`, `summary`, and `description` are allowed in Reference Objects
   - Any other properties alongside `$ref` are considered illegal siblings
   - This differs from Schema Objects in OAS 3.1, which CAN have `$ref` with siblings (due to JSON Schema 2020-12)
   - The rule OAS31.REF.SIBLING_NOT_ALLOWED enforces this restriction
