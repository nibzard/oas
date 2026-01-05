# Security Policy

## Default Stance: Offline-by-Default

oas-verify is designed to be **offline-by-default**. Network access is disabled unless explicitly enabled by the user.

This is a security-first design choice:
- Prevents SSRF (Server-Side Request Forgery) attacks
- Ensures reproducible validation (no external dependencies)
- Protects private internal networks from accidental exposure
- Makes audit trails deterministic

## Network Access

### Default Behavior

```
# These will FAIL by default if they attempt network access:
openapi: 3.1.0
components:
  schemas:
    RemoteSchema:
      $ref: https://example.com/schema.yaml  # BLOCKED by default
```

**Error code**: `OAS31.TOOL.REMOTE_REF_BLOCKED`

### Enabling Remote $ref

Remote `$ref` resolution requires explicit opt-in:

```bash
# Allow specific patterns (recommended)
oas-verify verify openapi.yaml --allow-remote-ref "https://example.com/*"
oas-verify verify openapi.yaml --allow-remote-ref "https://*.github.com/*"

# Allow all HTTPS (not recommended for production)
oas-verify verify openapi.yaml --allow-remote-ref "https://*"
```

**Pattern matching**:
- `*` matches any sequence of characters
- Only URL patterns are supported (no regex)
- Patterns are matched against the full ref URL

### SSRF Protections

When remote refs are enabled:

| Protection | Default | Configurable |
|------------|---------|--------------|
| Block private IP ranges | ✓ Yes | No |
| Block localhost/127.0.0.1 | ✓ Yes | No |
| Block link-local (169.254.0.0/16) | ✓ Yes | No |
| Block file:// protocol | ✓ Yes | No |
| HTTP(S) only | ✓ Yes | No |

**Blocked IP ranges** (always, even with allowlist):
- `127.0.0.0/8` (loopback)
- `10.0.0.0/8` (private Class A)
- `172.16.0.0/12` (private Class B)
- `192.168.0.0/16` (private Class C)
- `169.254.0.0/16` (link-local)
- `::1/128` (IPv6 loopback)
- `fc00::/7` (IPv6 private)
- `fe80::/10` (IPv6 link-local)

## Resource Bounds

oas-verify enforces resource limits to prevent DoS:

### Default Limits

| Resource | Default | Flag |
|----------|---------|------|
| Max document size | 10 MB | `--max-bytes` |
| Max $ref depth | 10 | `--max-ref-depth` |
| Max $ref count | 1000 | `--max-ref-count` |

### Example: Adjusting Limits

```bash
# Allow larger documents
oas-verify verify openapi.yaml --max-bytes 52428800  # 50 MB

# Allow deeper ref chains
oas-verify verify openapi.yaml --max-ref-depth 20

# Allow more ref resolutions
oas-verify verify openapi.yaml --max-ref-count 5000
```

## $ref Cycle Detection

oas-verify detects and prevents infinite `$ref` cycles:

```
# This cycle is detected:
# schema1.yaml: $ref: "#/definitions/schema2"
# schema2.yaml: $ref: "#/definitions/schema1"
```

**Error code**: `OAS31.REF.CYCLE_DETECTED`

Cycle detection:
- Tracks visited refs in a stack
- Reports the full cycle path for debugging
- Fails immediately when a cycle is detected

## Security Considerations for Integrations

### GitHub Actions

When using the GitHub Action:
- Use `allow_remote_ref` input sparingly
- Pin specific domains rather than wildcards
- Audit remote ref URLs in PRs

### CI/CD Pipelines

- Run validation before deployment gates
- Fail builds on ERROR-level issues
- Consider `--strict` mode (WARN → FAIL)
- Store fingerprints for drift detection

### Local Development

- Default offline mode is safe for air-gapped environments
- Use `--allow-remote-ref` only for trusted sources
- Consider committing canonicalized specs for reproducibility

## Vulnerability Disclosure

If you discover a security vulnerability:

1. **Do NOT** open a public issue
2. Email: security@oas-verify.dev (placeholder)
3. Include: reproduction steps, impact assessment, suggested fix
4. We will respond within 7 days with a remediation plan
5. Coordinated disclosure will be agreed upon before public release

## Security Updates

- Security advisories will be published in GitHub Security Advisories
- Critical vulnerabilities will trigger patch releases within 48 hours
- Dependabot is enabled for dependency tracking

## Related Documentation

- [RFC.md §10: Security Model](RFC.md#10-security-model) - Normative security requirements
- [TODO.md §6: $ref Resolver + Security Bounds](TODO.md) - Implementation tasks
