# OAS 3.1 Validation Rules Implementation Summary

## Date
2026-01-05

## Implemented Rules

### Parameter Object Rules

1. **OAS31.PARAMETER.MISSING_NAME**
   - Validates that Parameter Object has required `name` field
   - Error level: ERROR
   - Checks both path-level and operation-level parameters
   - Test case: `parameter-missing-name`

2. **OAS31.PARAMETER.MISSING_IN**
   - Validates that Parameter Object has required `in` field
   - Error level: ERROR
   - Checks both path-level and operation-level parameters
   - Test case: `parameter-missing-in`

3. **OAS31.PARAMETER.INVALID_IN_VALUE**
   - Validates that Parameter `in` value is one of: query, header, path, cookie
   - Error level: ERROR
   - Checks both path-level and operation-level parameters
   - JSON Pointer points to the `in` field itself
   - Test case: `parameter-invalid-in`

4. **OAS31.PARAMETER.PATH_REQUIRED_MUST_BE_TRUE**
   - Validates that path parameters have `required=true`
   - Error level: ERROR
   - Checks when `required` is explicitly false OR missing (defaults to false)
   - Spec: "If the parameter location is 'path', this property [required] is REQUIRED and its value MUST be true"
   - Test cases: `path-param-required-false`

### Response Object Rules

5. **OAS31.RESPONSE.MISSING_DESCRIPTION**
   - Validates that Response Object has required `description` field
   - Error level: ERROR
   - Checks responses in both path-level and operation-level
   - Test case: `response-no-description`

### RequestBody Object Rules

6. **OAS31.REQUESTBODY.CONTENT_REQUIRED**
   - Validates that RequestBody Object has required `content` field
   - Error level: ERROR
   - Test case: `requestbody-no-content`

### MediaType Object Rules

7. **OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE**
   - Validates that MediaType `schema` is a Schema Object
   - Error level: ERROR
   - Schema must be object or boolean (valid JSON Schema)
   - Rejects primitive types like string, number, etc.
   - Checks both requestBody and response content
   - Test case: `media-type-invalid-schema`

## File Structure

All rules implemented in: `/home/niko/oas/oas-verify/src/rules/mod.rs`

### Module Organization
- `parameter_rules` - Parameter object validation rules
- `response_rules` - Response object validation rules
- `requestbody_rules` - RequestBody object validation rules
- `media_type_rules` - MediaType object validation rules

## Rule Registry

All 7 rules registered in `OAS31_RULES` array:
```rust
// Parameter object rules
self.register(Box::new(parameter_rules::MissingName));
self.register(Box::new(parameter_rules::MissingIn));
self.register(Box::new(parameter_rules::InvalidInValue));
self.register(Box::new(parameter_rules::PathRequiredMustBeTrue));

// Response object rules
self.register(Box::new(response_rules::MissingDescription));

// RequestBody object rules
self.register(Box::new(requestbody_rules::ContentRequired));

// MediaType object rules
self.register(Box::new(media_type_rules::InvalidSchemaType));
```

## Unit Tests

Comprehensive unit tests added for all rules:
- 14 new unit tests covering FAIL and PASS scenarios
- Test file: `/home/niko/oas/oas-verify/src/rules/mod.rs` (tests module)
- Test script: `/home/niko/oas/oas-verify/test_new_rules.sh`

### Test Coverage
- Parameter rules: 6 tests
- Response rules: 2 tests
- RequestBody rules: 2 tests
- MediaType rules: 4 tests

## Torture Suite Alignment

All rules map to corresponding Torture Suite test cases:
- `parameter-missing-name` → OAS31.PARAMETER.MISSING_NAME
- `parameter-missing-in` → OAS31.PARAMETER.MISSING_IN
- `parameter-invalid-in` → OAS31.PARAMETER.INVALID_IN_VALUE
- `path-param-required-false` → OAS31.PARAMETER.PATH_REQUIRED_MUST_BE_TRUE
- `response-no-description` → OAS31.RESPONSE.MISSING_DESCRIPTION
- `requestbody-no-content` → OAS31.REQUESTBODY.CONTENT_REQUIRED
- `media-type-invalid-schema` → OAS31.MEDIA_TYPE.INVALID_SCHEMA_TYPE

## Implementation Notes

1. **JSON Pointer Format**: All issues use proper JSON Pointer escaping with `~0` for `~` and `~1` for `/`

2. **Path vs Operation Parameters**: All parameter rules check both:
   - Path-level parameters (directly under path item)
   - Operation-level parameters (under get/post/put/etc.)

3. **Path Parameter Rule**: The `PATH_REQUIRED_MUST_BE_TRUE` rule uses `.unwrap_or(false)` to catch both missing and explicitly false cases

4. **Media Type Schema Validation**: Follows OAS 3.1 spec where schema can be:
   - Schema Object (object with properties)
   - Reference Object (object with $ref)
   - Boolean (true/false for simple schemas)
   - Other JSON Schema constructs (object, array, etc.)
   - BUT NOT primitive types (string, number, null)

## Next Steps

Run Torture Suite to verify implementation:
```bash
cd /home/niko/oas/oas-verify
cargo test --lib
```

Update TODO.md to mark lines 257-263 as completed.

---

# Components and Security Scheme Rules - 2026-01-05

## Newly Implemented Rules

### Components Object Rules

1. **OAS31.COMPONENTS.INVALID_KEY_FORMAT**
   - Validates that component keys match pattern `^[a-zA-Z0-9._-]+$`
   - Error level: ERROR
   - Checks all component subsections: schemas, responses, parameters, examples, requestBodies, headers, securitySchemes, links, callbacks, pathItems
   - Uses regex for pattern matching
   - Test cases: `components-invalid-key` (FAIL), `valid-components-objects` (PASS)

### Security Scheme Rules

2. **OAS31.SEC.APIKEY_MISSING_NAME**
   - Validates that apiKey security scheme has required `name` field
   - Error level: ERROR
   - Checks all security schemes with type="apiKey"
   - Test case: `apikey-missing-name` (FAIL), `valid-apikey` (PASS)

3. **OAS31.SEC.APIKEY_MISSING_IN**
   - Validates that apiKey security scheme has required `in` field
   - Error level: ERROR
   - Checks all security schemes with type="apiKey"
   - Test case: `valid-apikey` (PASS)

4. **OAS31.SEC.HTTP_SCHEME_REQUIRED**
   - Validates that HTTP security scheme has required `scheme` field
   - Error level: ERROR
   - Checks all security schemes with type="http"
   - Works for both bearer and basic schemes
   - Test cases: `http-bearer-no-scheme` (FAIL), `http-no-scheme` (FAIL), `valid-http` (PASS)

5. **OAS31.SEC.OAUTH_FLOWS_REQUIRED**
   - Validates that OAuth2 security scheme has required `flows` field
   - Error level: ERROR
   - Checks all security schemes with type="oauth2"
   - Test cases: `oauth2-no-flows` (FAIL), `valid-oauth2` (PASS)

6. **OAS31.SEC.OPENID_URL_REQUIRED**
   - Validates that openIdConnect security scheme has required `openIdConnectUrl` field
   - Error level: ERROR
   - Checks all security schemes with type="openIdConnect"
   - Test cases: `openid-connect-missing-url` (FAIL), `valid-openid-connect` (PASS)

## Implementation Details

### Dependencies Added
- `regex = "1.10"` - For component key pattern validation

### Module Organization
- `components_rules` - Components object validation rules
- `security_scheme_rules` - Security Scheme object validation rules

### Rule Registry Updates
All 6 new rules registered in `OAS31_RULES` array:
```rust
// Components object rules
self.register(Box::new(components_rules::InvalidKeyFormat));

// Security Scheme object rules
self.register(Box::new(security_scheme_rules::ApiKeyMissingName));
self.register(Box::new(security_scheme_rules::ApiKeyMissingIn));
self.register(Box::new(security_scheme_rules::HttpSchemeRequired));
self.register(Box::new(security_scheme_rules::OAuthFlowsRequired));
self.register(Box::new(security_scheme_rules::OpenIdUrlRequired));
```

## Unit Tests

Comprehensive unit tests added for all new rules:
- 12 new unit tests covering FAIL and PASS scenarios
- Test file: `/home/niko/oas/oas-verify/src/rules/mod.rs` (tests module)

### Test Coverage
- Components rules: 2 tests
- Security Scheme rules: 10 tests

### Integration Tests
- Created `/home/niko/oas/oas-verify/tests/torture_suite_integration.rs`
- Tests run against actual Torture Suite test cases
- Verifies end-to-end validation behavior

## Torture Suite Alignment

All new rules map to corresponding Torture Suite test cases:
- `components-invalid-key` → OAS31.COMPONENTS.INVALID_KEY_FORMAT
- `valid-components-objects` → OAS31.COMPONENTS.INVALID_KEY_FORMAT (pass)
- `apikey-missing-name` → OAS31.SEC.APIKEY_MISSING_NAME
- `valid-apikey` → OAS31.SEC.APIKEY_* (pass)
- `http-bearer-no-scheme` → OAS31.SEC.HTTP_SCHEME_REQUIRED
- `http-no-scheme` → OAS31.SEC.HTTP_SCHEME_REQUIRED
- `valid-http` → OAS31.SEC.HTTP_SCHEME_REQUIRED (pass)
- `oauth2-no-flows` → OAS31.SEC.OAUTH_FLOWS_REQUIRED
- `valid-oauth2` → OAS31.SEC.OAUTH_FLOWS_REQUIRED (pass)
- `openid-connect-missing-url` → OAS31.SEC.OPENID_URL_REQUIRED
- `valid-openid-connect` → OAS31.SEC.OPENID_URL_REQUIRED (pass)

## Running Tests

```bash
# Run all unit tests
cargo test

# Run specific rule tests
cargo test test_components_invalid_key_format
cargo test test_apikey_missing_name
cargo test test_oauth2_missing_flows

# Run integration tests
cargo test --test torture_suite_integration

# Run test script
bash test_security_rules.sh
```

## Files Modified
1. `/home/niko/oas/oas-verify/src/rules/mod.rs` - Added rule implementations and tests
2. `/home/niko/oas/oas-verify/Cargo.toml` - Added regex dependency
3. `/home/niko/oas/TODO.md` - Marked lines 260-261 as complete

## Files Created
1. `/home/niko/oas/oas-verify/tests/torture_suite_integration.rs` - Integration tests
2. `/home/niko/oas/oas-verify/test_security_rules.sh` - Test script

## Implementation Notes

1. **Component Key Pattern**: Uses `LazyLock<Regex>` for efficient pattern matching across multiple validations

2. **All Component Subsections Checked**: The component key validation checks all 10 subsections defined in OAS 3.1 spec

3. **Security Scheme Type Detection**: Each rule checks the scheme type field before validating required fields, ensuring only relevant schemes are checked

4. **JSON Pointer Format**: All issues use proper JSON Pointer format with scheme name in the path

5. **Clear Error Messages**: Each error message specifies:
   - The security scheme type
   - The missing required field
   - The location (JSON Pointer)

