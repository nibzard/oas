# CI Workflow Templates

This directory contains reusable GitHub Actions workflow templates for signature verification and policy enforcement.

## Templates

### branch-protection.yml
**Purpose:** Enforce signature requirements on main branch

**Behavior:**
- Triggers on push to `main` branch
- Requires all OpenAPI specs to have valid attestations
- Blocks merges if specs are unsigned or signed by untrusted identities
- Fails fast - requires signature policy and trusted keys to be configured

**Required Configuration:**
1. Create `.github/signature-policy.json` OR set `SIGNATURE_POLICY` secret
2. Set `OAS_VERIFY_TRUSTED_KEY` secret with public key(s)

**Usage:**
```bash
# Copy template to workflows directory
cp .github/workflows/templates/branch-protection.yml .github/workflows/

# Customize for your repository
# - Adjust branch name if not using 'main'
# - Add additional trusted keys as needed
```

---

### pull-request-check.yml
**Purpose:** Allow unsigned specs during development, warn before merge

**Behavior:**
- Triggers on pull requests to `main` branch
- Allows unsigned specs (development-friendly)
- Warns about unsigned/untrusted specs
- Blocks only on invalid signatures (corrupted attestation files)
- Posts automated comment on PR with status summary

**Optional Configuration:**
- `.github/signature-policy.json` OR `SIGNATURE_POLICY` secret
- `OAS_VERIFY_TRUSTED_KEY` secret

**Usage:**
```bash
# Copy template to workflows directory
cp .github/workflows/templates/pull-request-check.yml .github/workflows/

# Customize for your repository
# - Adjust branch name if not using 'main'
# - Add custom messaging as needed
```

---

## Setup Instructions

### 1. Create Signature Policy

Create `.github/signature-policy.json`:

```json
{
  "allowed_signers": [
    {
      "identity": "ci@yourorg.com",
      "issuer": "https://github.com/login/oauth"
    },
    {
      "identity": "security@yourorg.com",
      "issuer": "https://github.com/login/oauth"
    }
  ]
}
```

### 2. Add Trusted Key to Secrets

```bash
# Export public key
oas-verify key-pair generate --public > key.pem

# Add to GitHub repo secrets as OAS_VERIFY_TRUSTED_KEY
gh secret set OAS_VERIFY_TRUSTED_KEY < key.pem
```

### 3. Copy and Customize Templates

```bash
# Branch protection (required for main)
cp .github/workflows/templates/branch-protection.yml .github/workflows/

# PR checks (allows unsigned during development)
cp .github/workflows/templates/pull-request-check.yml .github/workflows/
```

### 4. Commit and Push

```bash
git add .github/workflows/
git commit -m "Add signature verification workflows"
git push
```

---

## Workflow Behavior Comparison

| Scenario | branch-protection.yml | pull-request-check.yml |
|----------|----------------------|------------------------|
| Unsigned spec | ❌ BLOCKED | ⚠️ Warning |
| Invalid signature | ❌ BLOCKED | ❌ BLOCKED |
| Untrusted signer | ❌ BLOCKED | ⚠️ Warning |
| Valid signature | ✅ Pass | ✅ Pass |

---

## Advanced Configuration

### Multiple Trusted Keys

Add multiple keys to `.oas-verify/trusted-keys/`:

```yaml
- name: Setup trusted keys
  run: |
    mkdir -p ~/.oas-verify/trusted-keys

    # CI key
    echo "${{ secrets.CI_PUBLIC_KEY }}" > ~/.oas-verify/trusted-keys/ci.pem

    # Developer key
    echo "${{ secrets.DEV_PUBLIC_KEY }}" > ~/.oas-verify/trusted-keys/dev.pem

    # Security team key
    echo "${{ secrets.SECURITY_PUBLIC_KEY }}" > ~/.oas-verify/trusted-keys/security.pem
```

### Branch-Specific Policies

Different policies for different branches:

```yaml
on:
  push:
    branches:
      - main
      - release/**
```

### Custom Attestation Locations

```yaml
- name: Verify attestation
  run: |
    # Custom attestation directory
    ATTESTATION_DIR="attestations/${{ github.ref_name }}"
    ATTESTATION="${ATTESTATION_DIR}/$(basename ${spec%.*}).sigstore"
```

---

## Troubleshooting

### "No signature policy configured"

**Cause:** Missing policy file or secret

**Fix:** Create `.github/signature-policy.json` or add `SIGNATURE_POLICY` secret

### "Signer not in allowed_signers"

**Cause:** Attestation signed by identity not in policy

**Fix:** Add identity to `allowed_signers` list

### "No attestation found"

**Cause:** Spec file has no corresponding `.sigstore` file

**Fix:** Generate attestation:
```bash
oas-verify attest openapi.yaml --key-id your@identity.com
```

---

## See Also

- [verify-attestation.yml](../verify-attestation.yml) - Production attestation workflow
- [enterprise-policy-testing.yml](../enterprise-policy-testing.yml) - OPA policy testing
- [RFC.md](../../../RFC.md) - Policy enforcement design decisions
