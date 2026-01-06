# Signature Policy Configuration

This directory contains signature policy configuration for OpenAPI spec attestation verification.

## Files

- `signature-policy.json` - Active signature policy (create this to enforce)
- `signature-policy.example.json` - Example policy template

## Setup

### Option 1: Policy in Repository

Create `signature-policy.json` in this directory:

```json
{
  "version": "0.1.0",
  "trust_level": "standard",
  "allowed_signers": [
    {
      "identity": "alice@example.com",
      "email": "alice@example.com",
      "name": "Alice Engineer",
      "roles": ["admin"]
    }
  ]
}
```

### Option 2: Policy in GitHub Secrets

1. Copy the example policy
2. Add trusted signer identities (key fingerprints or emails)
3. Save as GitHub Secret `SIGNATURE_POLICY`

## Trust Levels

- `none` - No signature verification
- `standard` - Require valid signatures (default)
- `strict` - Additional checks (expiration, Rekor log, freshness)

## Adding Trusted Signers

### By Email

```json
{
  "identity": "alice@example.com",
  "email": "alice@example.com",
  "name": "Alice Engineer"
}
```

### By Key Fingerprint

```json
{
  "identity": "d4a5e6f7890123456789012345678901234567890123456789012345678901234",
  "name": "Production Signing Key"
}
```

## GitHub Actions Behavior

- **Main branch**: Blocks unsigned specs + specs from untrusted signers
- **Pull requests**: Blocks untrusted signatures, warns on unsigned

## CI/CD Integration

The workflow automatically:
1. Loads policy from `.github/signature-policy.json` or `SIGNATURE_POLICY` secret
2. Verifies all `.sigstore` attestation files
3. Fails PR/merge if signature is untrusted
4. Reports results in PR comments
