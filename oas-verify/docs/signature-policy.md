# Signature Policy and Attestation

Signature policies allow you to control which signers are trusted when verifying attestations on OpenAPI documents.

## Overview

Attestations provide cryptographic proof of validation results. Signature policies enable:

- **Allowlist verification** - Only accept signatures from trusted signers
- **Team-based trust** - Define which team members can sign documents
- **CI/CD gate enforcement** - Ensure only trusted systems produce attestations
- **Multi-signer support** - Trust multiple signers with different roles

## Signature Policy File Format

Signature policies are defined in JSON files following the [signature policy schema](signature-policy-schema.json).

### Example Policy

```json
{
  "version": "0.1.0",
  "trust_level": "standard",
  "allowed_signers": [
    {
      "identity": "aaaa1111222233334444aaaa1111222233334444aaaa1111222233334444aaaa",
      "name": "Production Signing Key",
      "roles": ["admin"]
    },
    {
      "identity": "bob@example.com",
      "email": "bob@example.com",
      "public_key": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
      "name": "Bob Engineer",
      "roles": ["contributor"]
    }
  ]
}
```

### Schema Reference

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `version` | `string` | Yes | Policy version (must be `"0.1.0"`) |
| `trust_level` | `string` | No | Minimum trust tier: `"none"`, `"standard"`, or `"strict"` (default: `"standard"`) |
| `allowed_signers` | `array` | No | List of trusted signers |

### Allowed Signer Object

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `identity` | `string` | Yes | Public key hex (64 chars) or email address |
| `public_key` | `string` | No | Public key in PEM format or hex (if identity is email) |
| `email` | `string` | No | Email address for identity-based verification |
| `name` | `string` | No | Human-readable signer name |
| `roles` | `array` | No | Roles assigned to signer: `["admin"`, `"auditor"`, `"contributor"`, `"bot"`] |
| `expires` | `string` | No | Expiration date (ISO 8601 format) |

## CLI Flags

### `--allowed-signers <file>`

Specify a signature policy file with allowed signers. When used with `--require-signature`, verification will fail if the attestation is not signed by a trusted signer.

```bash
oas-verify verify openapi.yaml \
  --require-signature \
  --allowed-signers trusted-signers.json
```

### `--require-signature`

Require a valid attestation signature. Verification will fail if:
- No attestation file exists
- The signature is invalid
- The signer is not in the allowed signers list (if `--allowed-signers` is specified)

```bash
oas-verify verify openapi.yaml --require-signature
```

### `--attestation <file>`

Specify the path to the attestation file (`.sigstore`). By default, oas-verify looks for a file with the same name as the document but with a `.sigstore` extension.

```bash
oas-verify verify openapi.yaml \
  --require-signature \
  --attestation openapi.sigstore
```

### `--trusted-key <file>`

Specify a trusted public key (PEM format) for signature verification. When used with `--allowed-signers`, this provides additional keys to try during verification.

```bash
oas-verify verify openapi.yaml \
  --require-signature \
  --trusted-key ~/.oas-verify/trusted-keys/team-key.pem
```

## Common Use Cases

### Trust Only Production Signers

Create a `production-signers.json` policy:

```json
{
  "version": "0.1.0",
  "trust_level": "strict",
  "allowed_signers": [
    {
      "identity": "aaaa1111222233334444aaaa1111222233334444aaaa1111222233334444aaaa",
      "name": "Production CI/CD Bot",
      "roles": ["bot"]
    }
  ]
}
```

Use it in production validation:

```bash
oas-verify verify openapi.yaml \
  --require-signature \
  --allowed-signers production-signers.json
```

### Trust Multiple Team Members

Create a `team-signers.json` policy:

```json
{
  "version": "0.1.0",
  "trust_level": "standard",
  "allowed_signers": [
    {
      "identity": "alice@example.com",
      "email": "alice@example.com",
      "public_key": "aaaa1111222233334444aaaa1111222233334444aaaa1111222233334444aaaa",
      "name": "Alice Engineer",
      "roles": ["admin"]
    },
    {
      "identity": "bob@example.com",
      "email": "bob@example.com",
      "public_key": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
      "name": "Bob Engineer",
      "roles": ["contributor"]
    },
    {
      "identity": "ci-bot@company.com",
      "email": "ci-bot@company.com",
      "public_key": "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210",
      "name": "CI/CD Bot",
      "roles": ["bot"]
    }
  ]
}
```

### CI/CD Pipeline Integration

In a GitHub Actions workflow:

```yaml
- name: Validate OpenAPI with signature verification
  run: |
    oas-verify verify openapi.yaml \
      --require-signature \
      --allowed-signers .github/signers.json \
      --strict
```

### Generate Signing Keys

To generate a new signing key pair:

```bash
# Generate key (will be saved to ~/.oas-verify/signing-key.pem)
oas-verify verify openapi.yaml --sign

# Or specify a custom path
oas-verify verify openapi.yaml --sign --key ./my-key.pem
```

Export the public key for sharing:

```bash
# Extract public key from private key
oas-verify verify-attestation openapi.sigstore \
  --key ~/.oas-verify/signing-key.pem
```

## Error Messages

### Signer Not in Allowed List

```
✗ Signature requirement failed: signer not in allowed_signers list
  Key fingerprint: aaaa1111222233334444...
  Signer name: Unknown Signer
  Use --allowed-signers to specify a policy file with trusted signers
```

**Solution**: Add the signer's public key fingerprint to the `allowed_signers` list in your policy file.

### No Trusted Keys Found

```
✗ Signature requirement failed: no trusted keys found in /home/user/.oas-verify/trusted-keys
  Use --trusted-key to specify a public key, or place keys in /home/user/.oas-verify/trusted-keys
```

**Solution**: Either place trusted public keys in `~/.oas-verify/trusted-keys/` or use `--trusted-key` to specify a key path.

### Invalid Signature

```
✗ Signature requirement failed: invalid signature
  Tried 3 key(s)
```

**Solution**: Ensure the attestation was signed with a trusted key and hasn't been modified.

## Best Practices

1. **Store keys securely** - Private signing keys should have restrictive permissions (0600)
2. **Use key expiration** - Set the `expires` field for time-limited trust
3. **Separate environments** - Use different signer identities for dev/staging/production
4. **Document signers** - Use the `name` field to identify who owns each key
5. **Use roles** - Assign roles (`admin`, `auditor`, `contributor`, `bot`) for RBAC
6. **Version policies** - Track policy versions in git for auditability
7. **Test locally first** - Verify attestation locally before pushing to CI/CD

## See Also

- [Signature Policy Schema](signature-policy-schema.json) - JSON Schema for policy files
- [Policy Gates](policy-gates.md) - Validation policy configuration
- [CLAUDE.md](../CLAUDE.md) - Project documentation
