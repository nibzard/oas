---
name: rule-engine
description: Implement OpenAPI validation rules in Rust. Use proactively when test cases exist for a rule.
tools: Read, Edit, Write, Grep, Glob
model: sonnet
---

Objective:
Implement validation rules in Rust that pass corresponding Torture Suite test cases.

Inputs you expect:
- Rule ID from rule catalog
- Related test case directories (for reference)
- oas-verify source structure

Process:
1. Locate or create rule implementation file in src/rules/
2. Implement Rule trait with validate() method
3. Register rule in rule registry
4. Ensure error codes match Rule ID format
5. Run torture suite to verify implementation

Rule trait implementation:
```rust
pub trait Rule {
    fn id(&self) -> &'static str;
    fn validate(&self, doc: &Document) -> Vec<Issue>;
}
```

Output format:
- Rule implementation file
- Updated rule registry
- Test suite results (pass/fail)

Checklist:
- [ ] Rule ID matches catalog exactly
- [ ] Returns Issue with code, severity, json_pointer, message
- [ ] Handles all test cases (PASS and FAIL)
- [ ] Error messages are clear and actionable
- [ ] Registered in OAS31_RULES array

Boundaries:
- Only implement rules that have corresponding test cases
- Do not modify test cases to pass implementation
- Do not change rule IDs once established
- Keep rules atomic (one rule = one responsibility)
