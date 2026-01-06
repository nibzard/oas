# Signature Policy Guide

This guide explains how to use signature policies to control trust requirements for attestation verification in oas-verify.

## Overview

Signature policies define trust requirements for validating signed attestations on OpenAPI documents. Policies control:

- **Trusted signers** - Which public keys/email identities are accepted
- **Key expiration** - Maximum key age and grace periods
- **Rekor integration** - Transparency log verification (enterprise tier)
- **Timestamp checks** - Freshness requirements for anti-replay
- **Fingerprint validation** - Document integrity verification
- **Validation outcome** - Required validation results (PASS/FAIL)
- **Revocation** - Key revocation and compromise handling

## Policy Schema

The signature policy schema is defined in [`docs/signature-policy-schema.json`](signature-policy-schema.json).

## Quick Start

### 1. Create a Policy File

**Standard trust policy** (`signature-policy.yaml`):

```yaml
version: "0.1.0"
trust_level: standard

allowed_signers:
  - identity: "alice@example.com"
    email: "alice@example.com"
    name: "Alice Engineer"
    roles: [admin]

key_expiration:
  enabled: true
  max_age_days: 365

fingerprint_checks:
  require_match: true

validation_outcome:
  require_pass: true
```

### 2. Use Policy with Verification

```bash
# Verify attestation with policy
oas-verify verify-attestation openapi.yaml.sigstore \
  --signature-policy signature-policy.yaml

# Verify document and require signature with policy
oas-verify verify openapi.yaml \
  --require-signature \
  --signature-policy signature-policy.yaml
```

## Trust Levels

### `none` - No Trust Requirements

**Use case**: Development environments, local testing, CI pipelines without security gates

```yaml
version: "0.1.0"
trust_level: none

allowed_signers: []
key_expiration:
  enabled: false
fingerprint_checks:
  require_match: false
validation_outcome:
  require_pass: false
  allow_errors: true
```

**Behavior**:
- Accepts any valid signature
- No key expiration checks
- No fingerprint matching required
- Accepts FAIL validations

### `standard` - Standard Trust (Recommended)

**Use case**: Production APIs, team collaboration, standard security posture

```yaml
version: "0.1.0"
trust_level: standard

allowed_signers:
  - identity: "team-lead@example.com"
    email: "team-lead@example.com"
    roles: [admin]

key_expiration:
  enabled: true
  max_age_days: 365
  grace_period_days: 30

fingerprint_checks:
  require_match: true

validation_outcome:
  require_pass: true
  allow_errors: false
```

**Behavior**:
- Requires signature from trusted signer
- Key expiration enforcement (1-year max age)
- Fingerprint must match document
- Only PASS outcomes accepted

### `strict` - Strict Trust

**Use case**: Critical production APIs, compliance requirements, high-security environments

```yaml
version: "0.1.0"
trust_level: strict

allowed_signers:
  - identity: "a1b2c3d4e5f6789012345678901234567890123456789012345678901234567890"
    public_key: |
      -----BEGIN OAS VERIFY PUBLIC KEY-----
      MCowBQYDK2VwAyEAqWK9RmCTYYo5QEVSs7tRwG+E1F1s9uKvFgN9p8xH1Y=
      -----END OAS VERIFY PUBLIC KEY-----
    roles: [admin]

key_expiration:
  enabled: true
  max_age_days: 90
  grace_period_days: 0

rekor_log_integration:
  enabled: true
  require_inclusion_proof: true

timestamp_checks:
  require_fresh: true
  max_age_seconds: 86400

fingerprint_checks:
  require_match: true
  allow_surface_fingerprint: false

validation_outcome:
  require_pass: true
  max_severity: "INFO"
```

**Behavior**:
- Limited trusted signers
- Short key lifespan (90 days)
- Rekor transparency log required
- Fresh attestations only (24-hour max age)
- Exact fingerprint match (no surface fingerprint)
- No issues allowed

## Policy Fields

### `allowed_signers`

List of trusted public keys or email identities.

```yaml
allowed_signers:
  # Email-based identity
  - identity: "alice@example.com"
    email: "alice@example.com"
    name: "Alice Engineer"
    roles:
      - admin
    expires: "2026-12-31T23:59:59Z"

  # Public key fingerprint (64 hex chars)
  - identity: "d4a5e6f7890123456789012345678901234567890123456789012345678901234"
    public_key: |
      -----BEGIN OAS VERIFY PUBLIC KEY-----
      MCowBQYDK2VwAyEAVd+5VpZ4E9Q==
      -----END OAS VERIFY PUBLIC KEY-----
    name: "Production Signing Key"
    roles:
      - contributor
```

**Roles**: `admin`, `auditor`, `contributor`, `bot`

### `key_expiration`

Key expiration enforcement settings.

```yaml
key_expiration:
  enabled: true
  max_age_days: 365
  grace_period_days: 30
```

- `enabled`: Enable/disable expiration checks
- `max_age_days`: Maximum key age in days (optional)
- `grace_period_days`: Grace period after expiration (optional)

### `rekor_log_integration`

Rekor transparency log integration (enterprise tier, requires network).

```yaml
rekor_log_integration:
  enabled: true
  log_server: "https://rekor.sigstore.dev"
  require_inclusion_proof: true
```

- `enabled`: Enable Rekor verification
- `log_server`: Rekor server URL (optional)
- `require_inclusion_proof`: Require valid inclusion proof

**Note**: Rekor integration is optional and disabled by default (offline-first design).

### `timestamp_checks`

Timestamp validation for anti-replay protection.

```yaml
timestamp_checks:
  require_fresh: true
  max_age_seconds: 86400
  allow_future_seconds: 60
```

- `require_fresh`: Require recent attestation
- `max_age_seconds`: Maximum attestation age in seconds (optional)
- `allow_future_seconds`: Clock skew tolerance in seconds (optional)

### `fingerprint_checks`

Document fingerprint validation settings.

```yaml
fingerprint_checks:
  require_match: true
  allow_surface_fingerprint: true
```

- `require_match`: Require fingerprint to match document
- `allow_surface_fingerprint`: Allow surface fingerprint (excludes descriptions/examples)

### `validation_outcome`

Required validation outcome in attestation.

```yaml
validation_outcome:
  require_pass: true
  allow_errors: false
  max_severity: "INFO"
```

- `require_pass`: Require PASS outcome
- `allow_errors`: Allow ERROR-level issues
- `max_severity`: Maximum allowed severity (`ERROR`, `WARN`, `INFO`)

### `revocation`

Key revocation settings.

```yaml
revocation:
  check_revocation: true
  revocation_list:
    - "0000000000000000000000000000000000000000000000000000000000000000"
    - "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
```

- `check_revocation`: Enable revocation checking
- `revocation_list`: List of revoked public key fingerprints (hex format)

## Example Policies

### Development Environment

```yaml
version: "0.1.0"
trust_level: none
allowed_signers: []
```

### Production API

```yaml
version: "0.1.0"
trust_level: standard

allowed_signers:
  - identity: "release-team@example.com"
    email: "release-team@example.com"
    roles: [admin]

key_expiration:
  enabled: true
  max_age_days: 365

fingerprint_checks:
  require_match: true

validation_outcome:
  require_pass: true
```

### Compliance/Audit

```yaml
version: "0.1.0"
trust_level: strict

allowed_signers:
  - identity: "release-manager@example.com"
    roles: [admin]
  - identity: "security-team@example.com"
    roles: [auditor]

key_expiration:
  enabled: true
  max_age_days: 90

rekor_log_integration:
  enabled: true
  require_inclusion_proof: true

timestamp_checks:
  require_fresh: true
  max_age_seconds: 604800

fingerprint_checks:
  require_match: true
  allow_surface_fingerprint: false

validation_outcome:
  require_pass: true
  max_severity: "INFO"

revocation:
  check_revocation: true
```

## CLI Integration

### Verify Attestation with Policy

```bash
oas-verify verify-attestation openapi.yaml.sigstore \
  --signature-policy policy.yaml
```

### Require Signature on Validation

```bash
oas-verify verify openapi.yaml \
  --require-signature \
  --signature-policy policy.yaml
```

### Allow Specific Signers (CLI Override)

```bash
oas-verify verify-attestation openapi.yaml.sigstore \
  --allowed-signers "alice@example.com" \
  --allowed-signers "bob@example.com"
```

## GitHub Actions Integration

### Require Signature on Main Branch

```yaml
name: Validate OpenAPI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3

      - name: Install oas-verify
        run: cargo install oas-verify

      - name: Validate with signature requirement
        run: |
          oas-verify verify openapi.yaml \
            --require-signature \
            --signature-policy .github/signature-policy.yaml
```

### Allow Unsigned on Feature Branches

```yaml
name: Validate OpenAPI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main, feature/*]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3

      - name: Install oas-verify
        run: cargo install oas-verify

      - name: Validate (strict on main, lax on PRs)
        run: |
          if [[ "${{ github.ref }}" == "refs/heads/main" ]]; then
            oas-verify verify openapi.yaml \
              --require-signature \
              --signature-policy .github/signature-policy-strict.yaml
          else
            oas-verify verify openapi.yaml \
              --signature-policy .github/signature-policy-dev.yaml
          fi
```

## Best Practices

### 1. Use Separate Policies for Environments

- **Development**: `trust_level: none`
- **Staging**: `trust_level: standard`
- **Production**: `trust_level: strict`

### 2. Rotate Keys Regularly

```yaml
key_expiration:
  enabled: true
  max_age_days: 90
```

### 3. Use Role-Based Access Control

```yaml
allowed_signers:
  - identity: "admin@example.com"
    roles: [admin]
  - identity: "contributor@example.com"
    roles: [contributor]
```

### 4. Enable Rekor for Compliance

```yaml
rekor_log_integration:
  enabled: true
  require_inclusion_proof: true
```

### 5. Maintain Revocation List

```yaml
revocation:
  check_revocation: true
  revocation_list:
    - "compromised_key_fingerprint_here"
```

### 6. Require Fresh Attestations

```yaml
timestamp_checks:
  require_fresh: true
  max_age_seconds: 86400
```

## Security Considerations

### Key Management

1. **Store private keys securely**: Use file permissions `0600`
2. **Rotate keys regularly**: 90-day max age for high-security environments
3. **Use hardware security modules (HSM)**: For critical production keys
4. **Backup keys securely**: Encrypted backups with access controls

### Policy Distribution

1. **Version control policies**: Track policy changes in git
2. **Sign policy files**: Use signatures to verify policy integrity
3. **Central policy repository**: Single source of truth for teams
4. **Policy review process**: Require review/approval for policy changes

### Threat Model

| Threat | Mitigation |
|--------|------------|
| Private key theft | File permissions, HSM, rotation |
| Signature forgery | Ed25519 cryptographic security |
| Replay attacks | Timestamp freshness checks |
| Policy tampering | Git history, policy signing |
| Key compromise | Revocation lists, rotation |

## Troubleshooting

### Policy Validation Errors

**Error**: `Invalid policy schema`

**Solution**: Validate policy against schema:

```bash
oas-verify validate-policy signature-policy.yaml
```

### Signature Verification Failures

**Error**: `Signature not from trusted signer`

**Solution**: Add signer to `allowed_signers`:

```yaml
allowed_signers:
  - identity: "signer@example.com"
```

**Error**: `Key expired`

**Solution**: Update `key_expiration.max_age_days` or rotate key.

### Rekor Integration Issues

**Error**: `Rekor verification failed`

**Solution**:
- Check network connectivity to Rekor server
- Disable Rekor for offline environments:

```yaml
rekor_log_integration:
  enabled: false
```

## References

- [Signature Policy Schema](signature-policy-schema.json)
- [Attestation Schema](attestation-schema.json)
- [Phase 3 RFC](rfc-phase3-attestations.md)
- [Policy Gates Documentation](../oas-verify/docs/policy-gates.md)
