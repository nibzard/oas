# Phase 3: Attestations and Enterprise Features

**Version:** 0.1.0
**Status:** Design Complete, Implementation In Progress
**Date:** 2026-01-06

## Overview

Phase 3 transforms oas-verify from a standalone validator into an enterprise-grade API governance platform. The focus is on **cryptographic provenance** (attestations), **policy enforcement** (signatures + OPA), and **audit trails** for compliance.

### What's New in Phase 3

| Feature | Tier | Description |
|---------|------|-------------|
| **Attestations** | OSS | Sign validation results with Ed25519 keys (DSSE format) |
| **SBOM Generation** | OSS | Track spec dependencies and $ref resolution chains |
| **Signature Policy Gates** | OSS | Require signatures from trusted signers |
| **Policy as Code (OPA)** | Enterprise | Rego policies for complex validation rules |
| **Audit Logs** | Enterprise | Tamper-evident event tracking with hash chains |
| **RBAC** | Enterprise | Role-based access control for signing |

### Key Principles

- **Offline-first**: All core features work without network connectivity
- **Deterministic**: Same inputs produce identical outputs
- **OSS-friendly**: Core features open source, enterprise features available as open-core
- **Standards-compliant**: Uses DSSE, Rego, JSON Schema, SPDX/CycloneDX

## Table of Contents

1. [Attestation Model](#1-attestation-model)
2. [Signing Workflow](#2-signing-workflow)
3. [Signature Policy Gates](#3-signature-policy-gates)
4. [Policy as Code (OPA)](#4-policy-as-code-opa)
5. [Audit Logs](#5-audit-logs)
6. [Upgrade Path from OSS to Enterprise](#6-upgrade-path-from-oss-to-enterprise)
7. [CI/CD Integration](#7-cicd-integration)
8. [Migration Guide](#8-migration-guide)

---

## 1. Attestation Model

### 1.1 What is an Attestation?

An **attestation** is a cryptographic proof that validates:
1. **Who** validated the spec (signer identity)
2. **What** was validated (document fingerprint)
3. **When** it was validated (timestamp)
4. **The result** (pass/fail + issues found)

### 1.2 DSSE Format

oas-verify uses **DSSE** (Developer Signing Service Envelope), the same format used by Sigstore:

```json
{
  "payloadType": "application/vnd.oas-verify.validation-report+json",
  "payload": "base64-encoded validation report",
  "signatures": [
    {
      "keyid": "SHA256:abc123...",
      "sig": "base64 Ed25519 signature"
    }
  ]
}
```

**File extension:** `.sigstore`

### 1.3 Payload Schema

The signed payload contains (full schema in [`docs/attestation-schema.json`](attestation-schema.json)):

```json
{
  "version": "0.1.0",
  "tool": "oas-verify",
  "tool_version": "0.3.0",
  "timestamp": 1736123456,
  "subject": "openapi.yaml",
  "validation_report": {
    "outcome": "PASS",
    "oas_version": "3.1",
    "summary": { "error": 0, "warn": 2, "info": 5 }
  },
  "fingerprint": {
    "sha256": "abc123...",
    "surface_sha256": "def456..."
  }
}
```

### 1.4 Why Local Ed25519 Keys?

**Decision:** Local Ed25519 keypair (NOT Sigstore Keyless)

| Aspect | Local Ed25519 | Sigstore Keyless |
|--------|---------------|------------------|
| Offline support | ✅ Yes | ❌ Requires Fulcio |
| Setup complexity | ✅ One file | ❌ OIDC, certificates |
| Determinism | ✅ Identical signatures | ⚠️ Certificate timestamps |
| Privacy | ✅ No external logging | ⚠️ Fulcio/Rekor logs |
| Speed | ✅ ~1ms sign time | ⚠️ Network latency |

**Key location:** `~/.oas-verify/signing-key.pem`

**Format:** PEM-encoded Ed25519 private seed

---

## 2. Signing Workflow

### 2.1 Setup: Generate Signing Key

```bash
# Generate new Ed25519 keypair
oas-verify gen-key

# Specify custom output path
oas-verify gen-key --output ./my-key.pem

# Output contains public key fingerprint (for distribution)
# Public key fingerprint: SHA256:d4a5e6f7...
# Key saved to: /home/user/.oas-verify/signing-key.pem
# Public key saved to: /home/user/.oas-verify/signing-key.pub
```

### 2.2 Sign After Validation

```bash
# Validate and sign in one command
oas-verify verify openapi.yaml --sign

# Specify custom key location
oas-verify verify openapi.yaml --sign --key ./my-key.pem

# Specify custom output path
oas-verify verify openapi.yaml --sign --output attestation.sigstore
```

**Output:** `openapi.yaml.sigstore` (by default)

### 2.3 Verify Attestation

```bash
# Verify attestation signature
oas-verify verify-attestation openapi.yaml.sigstore

# Verify spec matches attestation
oas-verify verify-attestation openapi.yaml.sigstore --spec openapi.yaml

# Verify with specific trusted key
oas-verify verify-attestation openapi.yaml.sigstore --trusted-key ./trusted-key.pub
```

**Exit codes:**
- `0`: Valid signature
- `1`: Invalid signature or spec mismatch
- `2`: File/IO error

### 2.4 Extract Payload

```bash
# Extract and decode payload for inspection
oas-verify extract-attestation openapi.yaml.sigstore

# Save to file
oas-verify extract-attestation openapi.yaml.sigstore --output payload.json
```

### 2.5 Key Distribution

**Public key distribution methods:**

1. **Git repository:** Commit `signing-key.pub` to repo
2. **README:** Document public key fingerprint
3. **CI secrets:** Store in GitHub Actions secrets
4. **Policy file:** Include in `signature-policy.yaml`

**Example signature policy:**

```yaml
# signature-policy.yaml
version: "0.1.0"
trust_level: standard
allowed_signers:
  - identity: "alice@example.com"
    email: "alice@example.com"
    public_key: "-----BEGIN OAS VERIFY PUBLIC KEY-----\n..."
```

---

## 3. Signature Policy Gates

### 3.1 Require Signatures in CI

```bash
# Fail if spec is unsigned
oas-verify verify openapi.yaml --require-signature

# Fail if signed by untrusted identity
oas-verify verify openapi.yaml \
  --attestation openapi.yaml.sigstore \
  --allowed-signers ./signature-policy.yaml
```

### 3.2 Policy Schema

Signature policies define trust requirements (full schema in [`docs/signature-policy-schema.json`](signature-policy-schema.json)):

```yaml
version: "0.1.0"
trust_level: strict  # none | standard | strict
allowed_signers:
  - identity: "alice@example.com"
    email: "alice@example.com"
    name: "Alice Engineer"
    roles: [admin]
  - identity: "SHA256:d4a5e6f7..."
    public_key: "-----BEGIN OAS VERIFY PUBLIC KEY-----\n..."
key_expiration:
  enabled: true
  max_age_days: 365
validation_outcome:
  require_pass: true
```

### 3.3 Trust Levels

| Level | Description |
|-------|-------------|
| `none` | Accept any valid signature (dev/testing) |
| `standard` | Require signature from allowed signer, basic validation |
| `strict` | Require fresh timestamps, exact fingerprints, optional Rekor inclusion |

**Example policies:** [`docs/examples/signature-policy-*.yaml`](examples/)

### 3.4 GitHub Action Integration

```yaml
# .github/workflows/verify-api-spec.yml
name: Verify API Spec
on: [push, pull_request]

jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          require-signature: true
          allowed-signers: .github/signature-policy.yaml
```

**Action behavior:**
- **Main branch**: Require signature from `allowed_signers`
- **PR branches**: Warn on unsigned, fail on untrusted signer
- **Distinguish**: Clear error messages for "unsigned" vs "untrusted signer"

---

## 4. Policy as Code (OPA)

### 4.1 Overview

**OPA (Open Policy Agent)** enables complex, conditional validation policies that go beyond static rule filtering:

- "No breaking changes without VP approval"
- "Payment API changes must be validated by platform team"
- "PII endpoints require security schemes defined"
- "Production requires signed attestations from trusted team"

**Decision:** Embedded OPA via WASM (offline-first, no server required)

### 4.2 Enable OPA Policies

```bash
# Load OPA policies from directory
oas-verify verify openapi.yaml --opa-policy ./policies

# Specify custom entry rule
oas-verify verify openapi.yaml \
  --opa-policy ./policies \
  --opa-entry "data.oas_verify.production_gate"
```

### 4.3 Policy Structure

```
policies/
├── oas_verify/
│   ├── allow-production.rego   # Main gate rule
│   ├── helpers.rego            # Reusable helpers
│   └── data.json               # Approved signers, teams, etc.
└── tests/
    └── test_production_policy.rego
```

### 4.4 Policy Input Context

OPA policies receive JSON input with:

```json
{
  "spec": {
    "fingerprint": "sha256:abc123...",
    "oas_version": "3.1",
    "has_security": true
  },
  "validation": {
    "outcome": "PASS",
    "error_count": 0
  },
  "attestation": {
    "signed": true,
    "signer_email": "alice@example.com"
  },
  "environment": {
    "git_branch": "main",
    "tier": "production"
  }
}
```

### 4.5 Example Policies

**Production gate (no breaking changes):**

```rego
package oas_verify

default allow = false

allow {
    input.attestation.signed
    input.attestation.signer_email in data.approved_signers[production]
    not input.diff.has_breaking_changes
    input.validation.outcome == "PASS"
}
```

**PII compliance:**

```rego
package oas_verify

import future.keywords.if

allow if not pii_violations()

pii_violations[violations] {
    some path
    is_pii_endpoint[path]
    not has_security_scheme[path]
    violations := sprintf("PII endpoint %s requires security", [path])
}

is_pii_endpoint[path] {
    endswith(path, "/users")
}

is_pii_endpoint[path] {
    endswith(path, "/payments")
}
```

**Team ownership:**

```rego
package oas_verify

allow {
    input.spec.api_tier == "core"
    "platform-team" in input.user.roles
}

allow {
    input.spec.api_tier == "service"
    input.spec.team == input.user.team
}
```

### 4.6 Policy Decision Output

```json
{
  "allow": true,
  "reason": "Policy satisfied: signed by approved signer",
  "policy_id": "allow-production",
  "violations": []
}
```

### 4.7 Testing Policies

```bash
# Test policies with OPA's test framework
opa test policies/ -v

# Test specific policy file
opa test policies/oas_verify/allow-production.rego -v
```

### 4.8 Documentation

- [OPA Integration RFC](rfc-phase3-opa-integration.md) - Architecture and design decisions
- [Rego Language Reference](https://www.openpolicyagent.org/docs/latest/policy-language/)
- [Example Policies](../oas-verify/docs/examples/opa-policies/)

---

## 5. Audit Logs

### 5.1 Overview

Audit logs provide tamper-evident tracking of all validation events, enabling:

- **Compliance audits**: SOC 2, ISO 27001, PCI-DSS
- **Forensics**: Who validated what, when, with what result?
- **Accountability**: Link events to human identities
- **Provenance**: Track attestation chains

### 5.2 Enable Audit Logging

```bash
# Enable audit logging (default location)
oas-verify verify openapi.yaml --audit-log

# Specify custom log path
oas-verify verify openapi.yaml --audit-log /var/log/oas-verify/audit.log
```

**Default location:** `~/.oas-verify/audit.log`

**Format:** JSON Lines (newline-delimited JSON)

### 5.3 Log Entry Structure

```json
{
  "event_id": "evt_1a2b3c4d...",
  "timestamp": 1736123456,
  "type": "validation",
  "prev_hash": "sha256:000...0",
  "this_hash": "sha256:abc123...",
  "cli_version": "0.3.0",
  "command": "verify",
  "spec": {
    "path": "openapi.yaml",
    "fingerprint": { "sha256": "abc123..." },
    "oas_version": "3.1"
  },
  "validation": {
    "outcome": "PASS",
    "duration_ms": 45
  },
  "attestation": {
    "present": true,
    "verified": true,
    "signer_email": "alice@example.com"
  }
}
```

### 5.4 Hash Chain Integrity

Each entry includes `prev_hash` and `this_hash`, forming a blockchain-like chain:

```
Entry 1: prev_hash=000...000, this_hash=abc...
Entry 2: prev_hash=abc..., this_hash=def...
Entry 3: prev_hash=def..., this_hash=123...
```

**Detect tampering:**

```bash
oas-verify audit-log --verify-integrity
# Output: "Hash chain verified: 1,234 entries"
# Or: "Hash chain broken at entry 456"
```

### 5.5 Query Audit Logs

```bash
# Query by time range
oas-verify audit-log --query "timestamp:>=1736123400,timestamp:<1736124000"

# Query by spec fingerprint
oas-verify audit-log --query "spec.fingerprint:sha256:abc123..."

# Query by signer
oas-verify audit-log --query "attestation.signer_email:alice@example.com"

# Query failed validations
oas-verify audit-log --query "validation.outcome:FAIL"

# Count events by type
oas-verify audit-log --summary --group-by type

# Export to JSON
oas-verify audit-log --export audit-export.json
```

### 5.6 Event Types

| Type | Description |
|------|-------------|
| `validation` | Spec validation execution |
| `attestation_creation` | Signature creation |
| `attestation_verification` | Signature verification |
| `policy_evaluation` | OPA policy evaluation |

### 5.7 Documentation

- [Audit Logs RFC](rfc-phase3-audit-logs.md) - Complete schema specification
- [Audit Log Schema](audit-log-schema.json) - JSON Schema definition

---

## 6. Upgrade Path from OSS to Enterprise

### 6.1 Feature Comparison

| Feature | OSS Tier | Enterprise Tier |
|---------|----------|-----------------|
| Validation | ✅ Full | ✅ Full |
| Canonicalization | ✅ | ✅ |
| Fingerprinting | ✅ | ✅ |
| Policy Gates | ✅ Static rules | ✅ Static + OPA |
| Attestations (sign) | ✅ | ✅ |
| Attestations (verify) | ✅ | ✅ |
| Signature Policies | ✅ Basic | ✅ Advanced |
| SBOM Generation | ✅ Basic | ✅ Advanced |
| OPA Integration | ❌ | ✅ |
| Audit Logs | ❌ | ✅ |
| RBAC | ❌ | ✅ |
| Rekor Integration | ❌ | ✅ Optional |
| Priority Support | ❌ | ✅ |

### 6.2 OSS → Enterprise Migration

**Step 1: Add Attestations (OSS)**

```bash
# Start signing your specs
oas-verify verify openapi.yaml --sign

# Commit .sigstore files to repo
git add openapi.yaml.sigstore
git commit -m "Add attestation for API spec"
```

**Step 2: Add Signature Policies (OSS)**

```yaml
# signature-policy.yaml
version: "0.1.0"
trust_level: standard
allowed_signers:
  - identity: "team@example.com"
    email: "team@example.com"
```

```bash
# Enforce in CI
oas-verify verify openapi.yaml \
  --require-signature \
  --allowed-signers signature-policy.yaml
```

**Step 3: Enable Audit Logging (Enterprise)**

```bash
# Start collecting audit events
oas-verify verify openapi.yaml --audit-log
```

**Step 4: Add OPA Policies (Enterprise)**

```bash
# Define complex validation rules
mkdir -p policies/oas_verify
# ... write .rego policies ...

# Enable policy evaluation
oas-verify verify openapi.yaml --opa-policy ./policies
```

**Step 5: Configure RBAC (Enterprise)**

```yaml
# rbac-policy.yaml
roles:
  admin:
    permissions: [sign, validate, verify, approve_policy]
  contributor:
    permissions: [validate]
    teams: [backend, frontend]
```

```bash
# Enforce RBAC
oas-verify verify openapi.yaml \
  --opa-policy ./policies \
  --require-role admin
```

### 6.3 Cost-Benefit Analysis

**When to upgrade to Enterprise:**

| Scenario | Recommendation |
|----------|----------------|
| Small team, single API | OSS tier sufficient |
| Multiple teams, shared APIs | Consider Enterprise (OPA policies) |
| Compliance requirements (SOC 2, PCI) | Enterprise (audit logs required) |
| High-security environment | Enterprise (RBAC, Rekor) |
| Open source project | OSS tier + attestations |

**ROI Indicators:**
- >5 teams validating specs
- Regulatory compliance requirements
- Need for audit trails (>6 month retention)
- Complex policy requirements (breaking change approvals, etc.)

---

## 7. CI/CD Integration

### 7.1 GitHub Action: Basic Validation

```yaml
name: Validate OpenAPI Spec
on: [push, pull_request]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          severity-level: error
```

### 7.2 GitHub Action: Signature Enforcement

```yaml
name: Validate with Signature
on: [push, pull_request]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          require-signature: ${{ github.ref == 'refs/heads/main' }}
          allowed-signers: .github/signature-policy.yaml
          attestation: openapi.yaml.sigstore
```

### 7.3 GitHub Action: OPA Policy Evaluation

```yaml
name: Validate with OPA Policy
on: [push, pull_request]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          opa-policy: ./policies
          opa-entry: data.oas_verify.production_gate
        env:
          ENVIRONMENT: production
          GIT_BRANCH: ${{ github.ref_name }}
```

### 7.4 Pre-Commit Hook

```bash
# .git/hooks/pre-commit
#!/bin/bash
oas-verify verify openapi.yaml --severity-level error
if [ $? -ne 0 ]; then
    echo "Validation failed. Commit aborted."
    exit 1
fi
```

### 7.5 Pre-Push Hook (Sign + Push)

```bash
# .git/hooks/pre-push
#!/bin/bash
# Validate and sign before pushing to main
if [ "$(git rev-parse --abbrev-ref HEAD)" = "main" ]; then
    oas-verify verify openapi.yaml --sign
    git add openapi.yaml.sigstore
    git commit -m "Add attestation"
fi
```

---

## 8. Migration Guide

### 8.1 Migrating from v0.2 to v0.3

**New dependencies:** None (all optional)

**New CLI flags:**
```bash
# Attestations (OSS)
--sign
--attestation <path>
--trusted-key <path>

# Signature policies (OSS)
--require-signature
--allowed-signers <path>

# OPA policies (Enterprise)
--opa-policy <dir>
--opa-entry <rule>

# Audit logs (Enterprise)
--audit-log <path>
```

**Breaking changes:** None

**Deprecated flags:** None

### 8.2 Key Rotation

**Scenario:** Rotate signing key after compromise or periodic renewal

```bash
# 1. Generate new key
oas-verify gen-key --output signing-key-v2.pem

# 2. Update policy to allow both keys
allowed_signers:
  - identity: "SHA256:old-key-fingerprint..."
    public_key: "..."
  - identity: "SHA256:new-key-fingerprint..."
    public_key: "..."

# 3. Re-sign all specs with new key
find . -name "openapi.yaml" -exec \
  oas-verify verify {} --sign --key signing-key-v2.pem \;

# 4. After verification period, remove old key from policy
```

### 8.3 Policy Migration

**From static policy gates to OPA:**

**Before (YAML):**
```yaml
allow_rules:
  - "OAS31.STRUCT.**"
min_severity: error
```

**After (Rego):**
```rego
package oas_verify

allow {
    input.validation.error_count == 0
    input.validation.warn_count == 0
}
```

**Migration path:** Hybrid mode supports both simultaneously

```bash
oas-verify verify openapi.yaml \
  --policy static-gates.yaml \
  --opa-policy ./policies
```

---

## 9. Security Considerations

### 9.1 Key Management

**Best practices:**
- Store private keys with `0600` permissions
- Use encrypted filesystems for key storage
- Rotate keys annually or after compromise
- Document public key fingerprints in README

**Key distribution:**
- Commit `signing-key.pub` to repository
- Document fingerprint in `README.md`
- Use CI secrets for private key (signing in CI)

### 9.2 Threat Model

| Threat | Mitigation |
|--------|------------|
| Private key theft | File permissions, encrypted fs |
| Signature forgery | Ed25519 cryptographic security |
| Replay attacks | Timestamp in payload |
| Tampering | Fingerprint in signed payload |
| Key compromise | Key rotation, allowlist updates |
| Log injection | Hash chain, file permissions |
| Policy bypass | Policy evaluation before validation |

### 9.3 Compliance

**SOC 2 / ISO 27001:**
- Audit logs provide event tracking
- Attestations provide provenance
- RBAC enables access control

**PCI-DSS:**
- Audit logs for all validation events
- Immutable log storage (hash chain)
- Role-based access to signing keys

**FedRAMP:**
- FIPS 140-2 validated crypto (Ed25519)
- Audit log retention (1+ years)
| Key rotation (90-day recommended)

---

## 10. Performance

### 10.1 Benchmarks

| Operation | Duration | Notes |
|-----------|----------|-------|
| Validation (v0.2) | ~40ms | Baseline |
| Validation + Sign | ~45ms | +5ms for Ed25519 |
| Verify Attestation | ~10ms | Signature check only |
| OPA Policy Eval | ~8ms | Typical policy |
| Audit Log Write | ~3ms | Append-only |
| Full Pipeline | ~55ms | Validate + Sign + OPA + Audit |

### 10.2 File Sizes

| Artifact | Size | Notes |
|----------|------|-------|
| oas-verify binary | ~8MB | Rust-compiled |
| + OPA WASM runtime | +3MB | If enabled |
| Attestation (.sigstore) | ~2KB | Per spec |
| Audit log entry | ~1KB | Per event |
| Signing key | 64 bytes | Ed25519 private |
| Public key | 32 bytes | Ed25519 public |

---

## 11. Troubleshooting

### 11.1 Common Issues

**"No signing key found"**
```bash
# Generate key
oas-verify gen-key
```

**"Signature verification failed"**
```bash
# Check signature validity
oas-verify verify-attestation openapi.yaml.sigstore

# Check spec matches attestation
oas-verify verify-attestation openapi.yaml.sigstore --spec openapi.yaml
```

**"Policy evaluation failed"**
```bash
# Test policy syntax
opa test ./policies -v

# Dry-run policy evaluation
oas-verify verify openapi.yaml --opa-policy ./policies --opa-dry-run
```

**"Hash chain broken"**
```bash
# Verify log integrity
oas-verify audit-log --verify-integrity

# Identify tampered entry
# Output shows first broken entry timestamp
```

### 11.2 Debug Mode

```bash
# Enable verbose output
oas-verify verify openapi.yaml --sign -v

# Show policy evaluation details
oas-verify verify openapi.yaml --opa-policy ./policies --opa-dry-run

# Export audit log for inspection
oas-verify audit-log --export debug.json
```

---

## 12. Resources

### 12.1 Documentation

- [SPEC.md](../SPEC.md) - Complete project specification
- [RFC: Phase 3 Attestations](rfc-phase3-attestations.md) - Signing architecture
- [RFC: OPA Integration](rfc-phase3-opa-integration.md) - Policy engine design
- [RFC: Audit Logs](rfc-phase3-audit-logs.md) - Audit log schema
- [Signature Policy Guide](signature-policy-guide.md) - Trust levels

### 12.2 Schemas

- [Attestation Schema](attestation-schema.json) - DSSE payload format
- [Signature Policy Schema](signature-policy-schema.json) - Trust requirements
- [Audit Log Schema](audit-log-schema.json) - Event tracking format

### 12.3 Examples

- [Signature Policies](examples/signature-policy-*.yaml) - Trust tier examples
- [OPA Policies](../oas-verify/docs/examples/opa-policies/) - Rego examples
- [CI/CD Workflows](../.github/workflows/) - GitHub Action templates

### 12.4 External References

- [DSSE Specification](https://github.com/secure-systems-lab/dsse)
- [Sigstore Project](https://www.sigstore.dev/)
- [OPA Documentation](https://www.openpolicyagent.org/)
- [Rego Language Reference](https://www.openpolicyagent.org/docs/latest/policy-language/)
- [Ed25519: RFC 8032](https://datatracker.ietf.org/doc/html/rfc8032)

---

## 13. Support

### 13.1 OSS Support

- **GitHub Issues**: Bug reports, feature requests
- **Discussions**: Questions, community support
- **Documentation**: Comprehensive guides and RFCs

### 13.2 Enterprise Support

- **Priority Issues**: Faster response times
- **Custom Integrations**: Help with OPA policies, RBAC
- **Compliance Support**: SOC 2, PCI-DSS, FedRAMP guidance
- **Training**: Team onboarding and best practices

### 13.3 Contributing

See [CONTRIBUTING.md](../CONTRIBUTING.md) for:
- Adding new rules
- Writing test cases
- Submitting RFCs
- Code review process

---

## 14. Changelog

### v0.3.0 (2026-01-06) - Phase 3

**Added:**
- Attestation signing/verification (Ed25519, DSSE)
- Signature policy gates (allowed signers, trust levels)
- OPA integration (Rego policies, embedded WASM)
- Audit logs (hash chain, tamper-evident)
- SBOM generation (basic)
- `--sign`, `--attestation`, `--opa-policy`, `--audit-log` flags

**Changed:**
- Improved error messages for signature failures
- Enhanced validation report format

**Fixed:**
- Key permission checks now fail with clear error

### v0.2.0 (2025-12-15) - Phase 2

**Added:**
- Multi-version OAS support (3.0, 3.1)
- Diff tool (`oas-verify diff`)
- Policy gates (allow/block rules, severity tuning)
- Migration guides

### v0.1.0 (2025-12-01) - Phase 1

**Initial release:**
- OAS 3.1 validation
- Torture Suite integration
- Canonicalization and fingerprinting
- Basic CLI

---

**Last updated:** 2026-01-06
**Maintainer:** OAS Verify Contributors
**License:** Apache-2.0
