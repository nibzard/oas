# Remote $ref Blocked by Default

## Purpose
Validates that remote $ref URLs are blocked by default per the tool's security policy (offline-by-default, no network without explicit allowlist).

## Specification Reference
OpenAPI 3.1 Specification Section 4.8.20 (Reference Object):
> The $ref property is a string value representing a URI reference to the location of the JSON being referenced.

While the OpenAPI spec permits remote references, this validator implements a **security-first default**:
- **No network by default** — prevents SSRF attacks and ensures reproducible validation
- **Explicit allowlist required** — remote refs only permitted with `--allow-remote-ref <pattern>`
- **Offline-by-default** — validation works without network access

This is a **tool policy rule** (OAS31.REF.REMOTE_BLOCKED), not a spec violation.

## Test Case
This test case provides an OAS document that attempts to use a remote $ref pointing to an external URL:

```yaml
schema:
  $ref: https://example.com/schemas/User.yaml
```

The document structure:
- Path `/users` with a GET operation
- Response schema uses a **remote** `$ref` with https:// URL
- No allowlist was provided to enable remote refs

## Expected Behavior
Validators MUST reject this document with outcome FAIL and report error rule `OAS31.REF.REMOTE_BLOCKED`.

Error details:
- **rule_id**: OAS31.REF.REMOTE_BLOCKED
- **json_pointer**: Location of the blocked remote $ref
- **message**: Clear explanation that remote refs require explicit allowlist
- **level**: ERROR

## Security Rationale
1. **SSRF Prevention**: Block uncontrolled network requests during validation
2. **Reproducibility**: Same input → same output, regardless of network state
3. **Determinism**: External content can change, breaking validation consistency
4. **Air-gapped Compatibility**: Validator must work in isolated environments

## Implementation Notes
Tools implementing this rule should:
- Detect `$ref` values starting with `http://` or `https://`
- Check if `--allow-remote-ref` pattern was provided
- If no allowlist matches, reject with OAS31.REF.REMOTE_BLOCKED
- Support glob patterns like `https://example.com/**/*.yaml` for allowlist

## Related Test Cases
- `valid-local-ref` (PASS): Shows allowed local $ref pattern
- `valid-all-local-refs` (PASS): Multiple local refs, no network
- `ref-not-found` (FAIL): Local ref resolution error (different issue)
