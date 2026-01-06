# Attestation Verification in CI/CD

This guide explains how to use attestation verification to ensure OpenAPI specs have valid cryptographic signatures.

## Overview

The attestation verification system ensures:
- All specs on `main` branch are signed with trusted keys
- Pull requests are validated for signature correctness
- Signature trust anchors are enforced through CI/CD

## Quick Start

### 1. Setup Trusted Keys

Add your trusted public key as a GitHub Secret:

```bash
# Export public key from your signing key
oas-verify verify-attestation ~/.oas-verify/signing-key.pem --show-public-key > public-key.pem

# Add to GitHub repository as secret named OAS_VERIFY_TRUSTED_KEY
cat public-key.pem | gh secret set OAS_VERIFY_TRUSTED_KEY
```

### 2. Enable Verification Workflow

The `.github/workflows/verify-attestation.yml` workflow automatically:
- Runs on every pull request
- Validates signatures on all OpenAPI specs
- Blocks merges to main with invalid/missing signatures
- Warns on unsigned specs in PRs

### 3. Sign Your Specs

```bash
# Sign a spec during validation
oas-verify verify openapi.yaml --sign

# This creates openapi.sigstore alongside your spec
```

## Workflow Modes

### Pull Request Mode (Default)

- ✅ Warns on unsigned specs
- ❌ Fails on invalid signatures
- Allows unsigned specs but provides visibility

### Main Branch Protection

- ❌ Blocks unsigned specs
- ❌ Blocks invalid signatures
- Requires all specs to be attested

## Using the Reusable Action

### Basic Usage

```yaml
- name: Verify spec signature
  uses: ./.github/actions/verify-attestation
  with:
    spec-path: 'path/to/openapi.yaml'
    enforce: true
```

### With Trusted Key

```yaml
- name: Verify spec signature
  uses: ./.github/actions/verify-attestation
  with:
    spec-path: 'path/to/openapi.yaml'
    trusted-key: ${{ secrets.OAS_VERIFY_TRUSTED_KEY }}
    enforce: true
```

### With Custom Attestation Path

```yaml
- name: Verify spec signature
  uses: ./.github/actions/verify-attestation
  with:
    spec-path: 'path/to/openapi.yaml'
    attestation-path: 'path/to/attestation.sigstore'
    enforce: true
```

### Non-Enforcing Mode (Warn Only)

```yaml
- name: Verify spec signature
  uses: ./.github/actions/verify-attestation
  with:
    spec-path: 'path/to/openapi.yaml'
    enforce: false
```

## Action Outputs

| Output | Description |
|--------|-------------|
| `verified` | `true` if signature verified successfully |
| `outcome` | `verified`, `unsigned`, or `failed` |
| `tool-version` | Version of oas-verify that created the attestation |
| `validation-outcome` | Validation result from attestation (`PASS`/`FAIL`) |

## Example Workflow

```yaml
name: Verify API Specs

on:
  pull_request:
    paths:
      - 'apis/**/*.yaml'

jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Verify User API
        uses: ./.github/actions/verify-attestation
        with:
          spec-path: 'apis/user-api.yaml'
          trusted-key: ${{ secrets.OAS_VERIFY_TRUSTED_KEY }}
          enforce: true

      - name: Verify Order API
        uses: ./.github/actions/verify-attestation
        with:
          spec-path: 'apis/order-api.yaml'
          trusted-key: ${{ secrets.OAS_VERIFY_TRUSTED_KEY }}
          enforce: true
```

## Trust Anchor Management

### Single Key Setup

For simple setups, use a single trusted key:

```yaml
- name: Setup trusted key
  run: |
    mkdir -p ~/.oas-verify/trusted-keys
    echo "${{ secrets.OAS_VERIFY_TRUSTED_KEY }}" > ~/.oas-verify/trusted-keys/main.pem
```

### Multiple Keys Setup

For teams with multiple trusted signers:

```yaml
- name: Setup trusted keys
  run: |
    mkdir -p ~/.oas-verify/trusted-keys
    echo "${{ secrets.TEAM_KEY_1 }}" > ~/.oas-verify/trusted-keys/team-1.pem
    echo "${{ secrets.TEAM_KEY_2 }}" > ~/.oas-verify/trusted-keys/team-2.pem
    echo "${{ secrets.BOT_KEY }}" > ~/.oas-verify/trusted-keys/bot.pem
```

### Key Rotation

To rotate keys:

1. Generate new signing key
2. Add new public key to trusted keys
3. Sign all specs with new key
4. Remove old key after transition period

## CI/CD Integration Patterns

### Pattern 1: Require Signatures on Main

```yaml
- name: Verify signatures
  if: github.ref == 'refs/heads/main'
  run: |
    oas-verify verify-attestation openapi.sigstore --key ~/.oas-verify/trusted-keys/main.pem
```

### Pattern 2: Allow Unsigned on Feature Branches

```yaml
- name: Verify signatures
  if: github.event_name == 'pull_request'
  run: |
    if [ -f openapi.sigstore ]; then
      oas-verify verify-attestation openapi.sigstore || true
    fi
```

### Pattern 3: Gradual Rollout

```yaml
- name: Verify signatures (warn mode)
  run: |
    if ! oas-verify verify-attestation openapi.sigstore 2>&1; then
      echo "::warning::Signature verification failed"
    fi
```

## Troubleshooting

### No Attestation Found

**Error**: `No attestation file found`

**Solution**: Sign your spec first:
```bash
oas-verify verify openapi.yaml --sign
```

### Signature Verification Failed

**Error**: `Signature verification failed`

**Solutions**:
1. Verify you're using the correct public key
2. Check the attestation file hasn't been modified
3. Ensure the spec hasn't changed since signing

### Key Not Found

**Error**: `No trusted keys found`

**Solution**: Add public keys to `~/.oas-verify/trusted-keys/` or use `--key` flag

## Security Best Practices

1. **Store private keys securely**: Never commit private keys
2. **Use GitHub Secrets**: Store public keys in repository secrets
3. **Rotate keys regularly**: Update signing keys periodically
4. **Verify before merge**: Enable branch protection rules
5. **Audit signatures**: Review attestation logs regularly

## Branch Protection Rules

To enforce signature verification on main branch:

1. Go to repository Settings → Branches
2. Add rule for `main` branch
3. Enable "Require status checks to pass"
4. Add "Verify Attestation Signatures" as required check
5. Enable "Do not allow bypassing"

## Next Steps

- [ ] Add trusted keys to GitHub Secrets
- [ ] Sign existing specs
- [ ] Enable branch protection
- [ ] Review attestation logs
- [ ] Set up key rotation schedule
