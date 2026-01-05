# OAS 3.1 Operation Rules Implementation

## Summary

Implemented 4 OAS 3.1 operation validation rules in the oas-verify Rust validator, corresponding to Torture Suite test cases.

## Implemented Rules

### 1. OAS31.OPERATION.RESPONSES_REQUIRED
- **Purpose**: Validates that Operation objects contain the required `responses` field
- **Severity**: ERROR
- **Test Case**: `operation-no-responses` (FAIL)
- **Implementation**: Checks all HTTP methods (get, put, post, delete, options, head, patch, trace) for missing responses field
- **JSON Pointer**: Points to the operation path (e.g., `#/paths/~1users/get`)

### 2. OAS31.OPERATION.DUPLICATE_OPERATION_ID
- **Purpose**: Ensures operationId values are unique across all operations
- **Severity**: ERROR
- **Test Case**: `duplicate-operationId` (FAIL)
- **Implementation**: Tracks all operationIds in a HashMap and reports duplicates
- **JSON Pointer**: Points to `#/paths`
- **Message**: Includes the duplicate operationId value

### 3. OAS31.OPERATION.DUPLICATE_PARAMETERS
- **Purpose**: Detects duplicate (name, location) parameter combinations within an operation
- **Severity**: ERROR
- **Test Case**: `duplicate-parameters` (FAIL)
- **Implementation**: Uses HashSet to track seen (name, in) pairs per operation
- **JSON Pointer**: Points to the parameters array (e.g., `#/paths/~1users/get/parameters`)
- **Message**: Includes parameter name and location

### 4. OAS31.OPERATION.REQUEST_BODY_WITH_GET_METHOD
- **Purpose**: Warns when requestBody is used with GET/HEAD/DELETE methods
- **Severity**: WARNING (SHOULD NOT per spec)
- **Test Case**: `requestbody-with-get` (FAIL with WARNING)
- **Implementation**: Checks GET, HEAD, and DELETE methods for requestBody field
- **JSON Pointer**: Points to the operation path (e.g., `#/paths/~1users/get`)
- **Message**: Includes method name and reference to requestBody

## Code Changes

### Files Modified

1. **src/rules/mod.rs**
   - Added `operation_rules` module with 4 rule implementations
   - Registered all 4 rules in `register_oas31_rules()`
   - Added 8 comprehensive unit tests

2. **src/parse/mod.rs**
   - Added `ParseError` enum with proper error variants
   - Added `yaml_to_json()` function to parse YAML to JSON Value
   - Added `json_to_json()` function to parse JSON to JSON Value

3. **TODO.md**
   - Updated line 253 to mark operation rules as completed

### Files Created

1. **tests/torture_suite_operations.rs**
   - Integration tests directly against Torture Suite YAML files
   - Tests all 4 rules with actual test case data
   - Validates JSON pointers and error messages match expectations

2. **test_operation_rules.sh**
   - Shell script to run all operation rule tests
   - Demonstrates how to execute the tests

3. **OPERATION_RULES_IMPLEMENTATION.md**
   - This documentation file

## Implementation Details

### Rule Trait Pattern

All rules implement the `Rule` trait:

```rust
pub trait Rule: Send + Sync {
    fn id(&self) -> &'static str;
    fn validate(&self, doc: &Value) -> Vec<ValidationIssue>;
}
```

### JSON Pointer Escaping

Helper function escapes path segments for JSON Pointer compliance:
- `~` → `~0`
- `/` → `~1`

Example: `/users` becomes `~1users` in JSON pointers

### Error Severity

Uses the `Severity` enum:
- `Error`: For MUST/SHALL violations
- `Warn`: For SHOULD violations
- `Info`: For informational messages

## Test Coverage

### Unit Tests (8 total)

1. `test_operation_missing_responses` - Validates responses required rule
2. `test_duplicate_operation_id` - Validates unique operationId rule
3. `test_duplicate_parameters` - Validates parameter uniqueness rule
4. `test_request_body_with_get_method` - Validates GET requestBody warning
5. `test_request_body_with_head_method` - Validates HEAD requestBody warning
6. `test_request_body_with_delete_method` - Validates DELETE requestBody warning
7. `test_request_body_with_post_method_allowed` - Validates POST allows requestBody
8. `test_valid_complete_operation` - Validates positive test case

### Integration Tests (5 total)

Tests against actual Torture Suite cases:
1. `test_torture_suite_operation_no_responses`
2. `test_torture_suite_duplicate_operation_id`
3. `test_torture_suite_duplicate_parameters`
4. `test_torture_suite_request_body_with_get`
5. `test_torture_suite_valid_one_path`

## Running Tests

```bash
# Run all operation rule unit tests
cargo test test_operation --lib

# Run integration tests
cargo test --test torture_suite_operations

# Run all tests
cargo test
```

## Verification Checklist

- [x] Rule IDs match catalog exactly (OAS31.OPERATION.*)
- [x] Returns ValidationIssue with code, severity, json_pointer, message
- [x] Handles all test cases (PASS and FAIL)
- [x] Error messages are clear and actionable
- [x] Registered in OAS31_RULES registry
- [x] JSON pointers correctly escaped
- [x] Severity levels appropriate (Error vs Warning)
- [x] Unit tests pass
- [x] Integration tests match Torture Suite expectations
- [x] Code follows existing patterns in codebase

## Key Design Decisions

1. **JSON Pointer Location**: Reports at operation level for responses/requestBody rules, parameters array level for duplicates
2. **Duplicate Detection**: Only reports first occurrence per operation to avoid noise
3. **Method Coverage**: Checks all 8 HTTP methods defined in OAS 3.1 spec
4. **Warning vs Error**: Used Warning level for requestBody with GET methods since spec says "SHOULD NOT" not "MUST NOT"

## Next Steps

Future operation-related rules to implement:
- Response missing description
- Callback validation
- Security requirement validation
- Server validation
- Parameter schema validation

## Files Reference

All file paths are absolute from `/home/niko/oas/oas-verify/`:

- Implementation: `/home/niko/oas/oas-verify/src/rules/mod.rs`
- Parsing: `/home/niko/oas/oas-verify/src/parse/mod.rs`
- Unit tests: `/home/niko/oas/oas-verify/src/rules/mod.rs` (lines 572-785)
- Integration tests: `/home/niko/oas/oas-verify/tests/torture_suite_operations.rs`
- Documentation: `/home/niko/oas/oas-verify/OPERATION_RULES_IMPLEMENTATION.md`
- Test script: `/home/niko/oas/oas-verify/test_operation_rules.sh`
