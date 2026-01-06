# Test Case Rationale

## Purpose
Test the --update-expect CLI flag functionality.

## Scenario
Intentionally incorrect expect.json to test --update-expect flag behavior.

## Expected Behavior
- **Outcome**: FAIL (intentionally wrong in normal runs)
- **Why**: This test case has a fake rule (TEST.FAKE_RULE) in expect.json that doesn't exist in the validator
- **Usage**: Run harness with --update-expect --i-know-what-im-doing flags to update expect.json with actual validation results
- **Note**: This test case will always show as FAIL in normal harness runs. Use --update-expect to test the update functionality.

## Related Rules
- Rule ID: TEST.FAKE_RULE (intentionally non-existent)
