# How to Enforce Signature Policies in CI/CD

**Version:** 0.1
**Date:** 2026-01-06
**Target Audience**: DevOps engineers, platform teams, CI/CD administrators

## Overview

This guide shows how to enforce signature policies in CI/CD pipelines using oas-verify. You'll learn how to:

1. Require signatures for production API specs
2. Verify signer identities
3. Enforce trust levels (none/standard/strict)
4. Integrate with GitHub Actions, GitLab CI, Jenkins, and more

## Table of Contents

1. [Quick Start](#quick-start)
2. [GitHub Actions](#github-actions)
3. [GitLab CI](#gitlab-ci)
4. [Jenkins](#jenkins)
5. [Advanced Patterns](#advanced-patterns)
6. [Troubleshooting](#troubleshooting)
7. [Best Practices](#best-practices)

---

## Quick Start

### 1. Create a Signature Policy

Create `.github/signature-policy.yaml`:

```yaml
version: "0.1.0"
trust_level: standard
allowed_signers:
  - identity: "team@example.com"
    email: "team@example.com"
    name: "Platform Team"
  - identity: "SHA256:d4a5e6f7890123456789012345678901234567890123456789012345678901234"
    public_key: "-----BEGIN OAS VERIFY PUBLIC KEY-----\nMCowBQYDK2VwAyEA..."
```

### 2. Sign Your API Specs

```bash
# Generate signing key (one-time)
oas-verify gen-key

# Sign your spec
oas-verify verify openapi.yaml --sign

# Commit the attestation
git add openapi.yaml.sigstore
git commit -m "Add attestation for API spec"
```

### 3. Add CI Check

```yaml
# .github/workflows/verify-api-spec.yml
- uses: oas-verify/actions@v1
  with:
    spec: openapi.yaml
    require-signature: true
    allowed-signers: .github/signature-policy.yaml
```

---

## GitHub Actions

### Basic Signature Enforcement

**Workflow**: `.github/workflows/verify-api-spec.yml`

```yaml
name: Verify API Spec
on: [push, pull_request]

jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Verify API spec with signature
        uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          require-signature: true
          allowed-signers: .github/signature-policy.yaml
          attestation: openapi.yaml.sigstore
```

### Environment-Specific Policies

**Main branch**: Require signatures from approved signers
**Feature branches**: Warn on unsigned, don't fail

```yaml
name: Verify API Spec
on: [push, pull_request]

jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Verify API spec (main branch)
        if: github.ref == 'refs/heads/main'
        uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          require-signature: true
          allowed-signers: .github/signature-policy.yaml
          attestation: openapi.yaml.sigstore

      - name: Verify API spec (feature branches)
        if: github.ref != 'refs/heads/main'
        uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          require-signature: false  # Warn only
          allowed-signers: .github/signature-policy.yaml
          attestation: openapi.yaml.sigstore
          fail-on-untrusted: true  # Still fail on untrusted signer
```

### Multi-Spec Verification

```yaml
name: Verify All API Specs
on: [push, pull_request]

jobs:
  verify:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        spec:
          - path: apis/users.yaml
            attestation: apis/users.yaml.sigstore
          - path: apis/payments.yaml
            attestation: apis/payments.yaml.sigstore
          - path: apis/orders.yaml
            attestation: apis/orders.yaml.sigstore
    steps:
      - uses: actions/checkout@v4

      - name: Verify ${{ matrix.spec.path }}
        uses: oas-verify/actions@v1
        with:
          spec: ${{ matrix.spec.path }}
          require-signature: true
          allowed-signers: .github/signature-policy.yaml
          attestation: ${{ matrix.spec.attestation }}
```

### Matrix Signing (Multiple Environments)

**Scenario**: Different signers for dev/staging/production

```yaml
# .github/signature-policy-prod.yaml
version: "0.1.0"
trust_level: strict
allowed_signers:
  - identity: "prod-approver@example.com"
    email: "prod-approver@example.com"

# .github/signature-policy-dev.yaml
version: "0.1.0"
trust_level: none  # Any signature OK for dev
```

```yaml
# .github/workflows/verify-api-spec.yml
name: Verify API Spec
on: [push, pull_request]

jobs:
  verify-prod:
    runs-on: ubuntu-latest
    if: github.ref == 'refs/heads/main'
    steps:
      - uses: actions/checkout@v4
      - uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          require-signature: true
          allowed-signers: .github/signature-policy-prod.yaml

  verify-dev:
    runs-on: ubuntu-latest
    if: github.ref != 'refs/heads/main'
    steps:
      - uses: actions/checkout@v4
      - uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          require-signature: true
          allowed-signers: .github/signature-policy-dev.yaml
```

### Using Trusted Keys from Secrets

```yaml
name: Verify API Spec
on: [push, pull_request]

jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Setup trusted key
        run: |
          echo "${{ secrets.TRUSTED_PUBLIC_KEY }}" > /tmp/trusted-key.pub

      - name: Verify with trusted key
        uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          require-signature: true
          trusted-key: /tmp/trusted-key.pub
          attestation: openapi.yaml.sigstore
```

### Custom Exit Codes

```yaml
name: Verify API Spec
on: [push, pull_request]

jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Verify API spec
        id: verify
        uses: oas-verify/actions@v1
        continue-on-error: true
        with:
          spec: openapi.yaml
          require-signature: true
          allowed-signers: .github/signature-policy.yaml

      - name: Check result
        if: steps.verify.outcome != 'success'
        run: |
          echo "::error::API spec verification failed"
          exit 1
```

---

## GitLab CI

### Basic Pipeline

**File**: `.gitlab-ci.yml`

```yaml
stages:
  - verify

verify-api-spec:
  stage: verify
  image: oasverify/cli:latest
  script:
    - oas-verify verify openapi.yaml
        --require-signature
        --allowed-signers .gitlab/signature-policy.yaml
        --attestation openapi.yaml.sigstore
  artifacts:
    reports:
      # Upload validation report
      junit: validation-report.xml
```

### Environment-Specific Policies

```yaml
stages:
  - verify

verify:prod:
  stage: verify
  image: oasverify/cli:latest
  script:
    - oas-verify verify openapi.yaml
        --require-signature
        --allowed-signers .gitlab/signature-policy-prod.yaml
        --attestation openapi.yaml.sigstore
  rules:
    - if: '$CI_COMMIT_REF_NAME == "main"'

verify:dev:
  stage: verify
  image: oasverify/cli:latest
  script:
    - oas-verify verify openapi.yaml
        --require-signature
        --allowed-signers .gitlab/signature-policy-dev.yaml
        --attestation openapi.yaml.sigstore
  rules:
    - if: '$CI_COMMIT_REF_NAME != "main"'
  allow_failure: true  # Warn only on dev branches
```

### Using CI/CD Variables

```yaml
stages:
  - verify

verify-api-spec:
  stage: verify
  image: oasverify/cli:latest
  before_script:
    # Setup trusted key from CI/CD variable
    - echo "$TRUSTED_PUBLIC_KEY" > /tmp/trusted-key.pub
  script:
    - oas-verify verify openapi.yaml
        --require-signature
        --trusted-key /tmp/trusted-key.pub
        --attestation openapi.yaml.sigstore
```

---

## Jenkins

### Declarative Pipeline

**File**: `Jenkinsfile`

```groovy
pipeline {
    agent any

    stages {
        stage('Verify API Spec') {
            steps {
                sh '''
                    oas-verify verify openapi.yaml \
                        --require-signature \
                        --allowed-signers .jenkins/signature-policy.yaml \
                        --attestation openapi.yaml.sigstore
                '''
            }
        }
    }

    post {
        failure {
            mail to: 'team@example.com',
                 subject: "API spec verification failed: ${env.JOB_NAME}",
                 body: "Check ${env.BUILD_URL} for details."
        }
    }
}
```

### Environment-Aware Verification

```groovy
pipeline {
    agent any

    environment {
        POLICY_FILE = "${env.BRANCH_NAME == 'main' ? '.jenkins/signature-policy-prod.yaml' : '.jenkins/signature-policy-dev.yaml'}"
    }

    stages {
        stage('Verify API Spec') {
            steps {
                sh """
                    oas-verify verify openapi.yaml \
                        --require-signature \
                        --allowed-signers ${POLICY_FILE} \
                        --attestation openapi.yaml.sigstore
                """
            }
        }
    }
}
```

---

## Advanced Patterns

### 1. Branch Protection Rules

**GitHub**: Settings → Branches → Add rule

```
Branch: main
✅ Require status checks to pass before merging
  - verify-api-spec
✅ Require branches to be up to date before merging
```

### 2. Signed Commit Verification

**Combine with**: Signed commit verification

```yaml
- name: Check commit signature
  uses: zachborries/commit-signature-check@v1
  with:
    branch: main

- name: Verify API spec
  uses: oas-verify/actions@v1
  with:
    spec: openapi.yaml
    require-signature: true
```

### 3. Automatic Signing in CI

**Sign specs automatically after successful validation**

```yaml
name: Validate and Sign API Spec
on:
  push:
    branches: [main]

jobs:
  validate-and-sign:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Setup signing key
        env:
          SIGNING_KEY: ${{ secrets.SIGNING_KEY }}
        run: |
          echo "$SIGNING_KEY" > ~/.oas-verify/signing-key.pem
          chmod 0600 ~/.oas-verify/signing-key.pem

      - name: Validate and sign
        run: |
          oas-verify verify openapi.yaml --sign

      - name: Commit attestation
        run: |
          git config user.name "CI Bot"
          git config user.email "ci@example.com"
          git add openapi.yaml.sigstore
          git commit -m "Add attestation [skip ci]"
          git push
```

### 4. Policy as Code (OPA Integration)

**Enterprise tier**: Use OPA policies for complex rules

```yaml
name: Verify with OPA Policy
on: [push, pull_request]

jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Verify API spec
        uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          require-signature: true
          allowed-signers: .github/signature-policy.yaml
          opa-policy: ./policies
          opa-entry: data.oas_verify.production_gate
```

### 5. Audit Log Collection

**Enterprise tier**: Collect audit logs for compliance

```yaml
name: Verify with Audit Log
on: [push, pull_request]

jobs:
  verify:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Setup audit log
        run: mkdir -p ~/.oas-verify

      - name: Verify with audit logging
        uses: oas-verify/actions@v1
        with:
          spec: openapi.yaml
          require-signature: true
          audit-log: ~/.oas-verify/audit.log

      - name: Upload audit log
        uses: actions/upload-artifact@v4
        with:
          name: audit-log
          path: ~/.oas-verify/audit.log
          retention-days: 90
```

### 6. Compliance Reporting

**Generate compliance reports from audit logs**

```yaml
name: Compliance Report
on:
  schedule:
    - cron: '0 0 * * 0'  # Weekly

jobs:
  report:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Download audit logs
        uses: actions/download-artifact@v4
        with:
          name: audit-log

      - name: Generate compliance report
        run: |
          oas-verify audit-log
            --query "timestamp:>=${{ github.event.schedule }}]"
            --export compliance-report.json

      - name: Upload report
        uses: actions/upload-artifact@v4
        with:
          name: compliance-report
          path: compliance-report.json
```

---

## Troubleshooting

### Issue: "No attestation found"

**Error**:
```
Error: No attestation found for openapi.yaml
```

**Solution**:
```bash
# Sign the spec
oas-verify verify openapi.yaml --sign

# Or use --require-signature:false for dev branches
```

### Issue: "Invalid signature"

**Error**:
```
Error: Signature verification failed
```

**Solutions**:
```bash
# Check attestation file exists
ls -l openapi.yaml.sigstore

# Verify signature manually
oas-verify verify-attestation openapi.yaml.sigstore

# Check trusted key
cat .github/signature-policy.yaml
```

### Issue: "Signer not in allowed_signers"

**Error**:
```
Error: Signer alice@example.com not in allowed_signers list
```

**Solutions**:
```yaml
# Add signer to policy
allowed_signers:
  - identity: "alice@example.com"
    email: "alice@example.com"
    name: "Alice Engineer"
```

### Issue: "Key file not found"

**Error**:
```
Error: Signing key not found at ~/.oas-verify/signing-key.pem
```

**Solution**:
```bash
# Generate key
oas-verify gen-key

# Or specify custom key
oas-verify verify openapi.yaml --sign --key ./my-key.pem
```

---

## Best Practices

### 1. Separate Policies by Environment

```
.github/
├── signature-policy-dev.yaml      # Any signature OK
├── signature-policy-staging.yaml  # Team signatures only
└── signature-policy-prod.yaml     # Strict, approved signers only
```

### 2. Rotate Keys Regularly

```bash
# Generate new key
oas-verify gen-key --output signing-key-v2.pem

# Update policy to allow both keys
allowed_signers:
  - identity: "SHA256:old-key..."
  - identity: "SHA256:new-key..."

# Re-sign all specs
find . -name "openapi.yaml" -exec \
  oas-verify verify {} --sign --key signing-key-v2.pem \;
```

### 3. Use GitHub Secrets for Keys

```yaml
env:
  SIGNING_KEY: ${{ secrets.SIGNING_KEY }}
  TRUSTED_KEY: ${{ secrets.TRUSTED_KEY }}
```

### 4. Require Signatures on Main Branch Only

```yaml
- if: github.ref == 'refs/heads/main'
  with:
    require-signature: true
- if: github.ref != 'refs/heads/main'
  with:
    require-signature: false
```

### 5. Fail Fast on Untrusted Signers

```yaml
- uses: oas-verify/actions@v1
  with:
    spec: openapi.yaml
    require-signature: true
    fail-on-untrusted: true  # Always fail on untrusted signer
```

### 6. Document Public Keys in README

```markdown
## Signing Keys

Our API specs are signed by:
- Alice Engineer (SHA256:d4a5e6f7...) - Backend team
- Bob Architect (SHA256:abc123...) - Platform team

Public keys: [trusted-keys/](trusted-keys/)
```

### 7. Use Branch Protection Rules

**GitHub**: Settings → Branches → Add rule → main
- ✅ Require status checks to pass
- ✅ Require "verify-api-spec" to pass

### 8. Monitor Signature Verification Failures

```yaml
- name: Notify on failure
  if: failure()
  uses: actions/github-script@v7
  with:
    script: |
      github.rest.issues.createComment({
        issue_number: context.issue.number,
        owner: context.repo.owner,
        repo: context.repo.repo,
        body: '❌ API spec signature verification failed'
      })
```

---

## Examples Repository

**Template repository**: `github.com/oas-verify/signature-policy-examples`

Includes:
- Example signature policies (dev/staging/prod)
- CI/CD workflow templates (GitHub, GitLab, Jenkins)
- Pre-commit hooks
- Automated signing scripts
- Compliance report templates

---

**Last updated**: 2026-01-06
**Version**: 0.1.0
**Related docs**:
- [PHASE3.md](PHASE3.md) - Complete Phase 3 guide
- [Signature Policy Schema](signature-policy-schema.json) - Policy format
- [RFC: Phase 3 Attestations](rfc-phase3-attestations.md) - Signing architecture
