# Enterprise Feature Comparison: OSS vs. Enterprise

**Version:** 0.1
**Date:** 2026-01-06

## Overview

oas-verify follows an **open-core** business model: core features are open source (OSS), while enterprise features require a commercial license. This document provides a detailed comparison of features across tiers.

## Feature Matrix

| Feature Category | OSS Tier (Free) | Enterprise Tier (Paid) |
|------------------|-----------------|----------------------|
| **Validation** | | |
| OpenAPI 3.0/3.1 validation | ✅ Full | ✅ Full |
| Torture Suite compatibility | ✅ 100% pass rate | ✅ 100% pass rate |
| Rule engine (58+ rules) | ✅ Full | ✅ Full |
| Canonicalization | ✅ JCS (RFC 8785) | ✅ JCS (RFC 8785) |
| Fingerprinting | ✅ SHA-256 | ✅ SHA-256 |
| Report formats | ✅ JSON, text, SARIF | ✅ JSON, text, SARIF |
| CLI | ✅ Full | ✅ Full |
| GitHub Action | ✅ Basic validation | ✅ Advanced validation |
| **Policy Gates** | | |
| Static policy files (YAML/JSON) | ✅ Allow/block rules | ✅ Allow/block rules |
| Severity tuning | ✅ WARN → ERROR | ✅ WARN → ERROR |
| Rule pattern matching | ✅ Glob patterns | ✅ Glob patterns |
| **Attestations** | | |
| Sign validation results | ✅ Ed25519 (DSSE) | ✅ Ed25519 (DSSE) |
| Verify attestations | ✅ Signature verification | ✅ Signature verification |
| Signature policy gates | ✅ Basic allowed_signers | ✅ Advanced allowed_signers |
| Trust levels | ✅ none, standard | ✅ none, standard, strict |
| Key management | ✅ Manual | ✅ + HSM support |
| Key rotation | ✅ Manual scripts | ✅ Automated rotation |
| **SBOM Generation** | | |
| Dependency tracking | ✅ Basic $ref chain | ✅ Advanced dependency graph |
| SBOM format | ✅ SPDX (basic) | ✅ SPDX + CycloneDX |
| External deps metadata | ❌ | ✅ Version, license, risk |
| **Policy as Code** | | |
| OPA/Rego policies | ❌ | ✅ Embedded WASM |
| Policy testing | ❌ | ✅ OPA test framework |
| External data loading | ❌ | ✅ JSON/YAML data files |
| Policy evaluation | ❌ | ✅ <10ms per eval |
| **Audit Logs** | | |
| Event logging | ❌ | ✅ JSON Lines format |
| Hash chain integrity | ❌ | ✅ Tamper-evident |
| Log querying | ❌ | ✅ Rich query interface |
| Log export | ❌ | ✅ JSON export |
| Integrity verification | ❌ | ✅ --verify-integrity flag |
| Log rotation | ❌ | ✅ Automatic rotation |
| Compression | ❌ | ✅ Gzip compression |
| **Access Control** | | |
| Role-based access control (RBAC) | ❌ | ✅ Admin/Auditor/Contributor |
| Permission enforcement | ❌ | ✅ sign/validate/verify/approve |
| Team mapping | ❌ | ✅ Email/domain-based |
| SSO integration | ❌ | ✅ OIDC/SAML |
| **Transparency Log** | | |
| Rekor integration | ❌ | ✅ Optional inclusion proofs |
| Log server config | ❌ | ✅ Customizable endpoints |
| Inclusion proofs | ❌ | ✅ Merkle tree verification |
| **Compliance** | | |
| SOC 2 support | ⚠️ Partial | ✅ Full audit trails |
| PCI-DSS support | ⚠️ Partial | ✅ Full audit trails |
| FedRAMP support | ❌ | ✅ FIPS-validated crypto |
| Compliance reports | ❌ | ✅ Automated reports |
| **Support** | | |
| Community support | ✅ GitHub Issues | ✅ GitHub Issues |
| Documentation | ✅ Comprehensive | ✅ Comprehensive + internal guides |
| SLA | ❌ | ✅ 99.9% uptime SLA |
| Priority support | ❌ | ✅ Email + Slack |
| Training | ❌ | ✅ Team onboarding |
| Custom integrations | ❌ | ✅ Professional services |
| **Integrations** | | |
| REST API | ❌ | ✅ Validation API |
| Webhooks | ❌ | ✅ Validation events |
| CI/CD templates | ✅ Basic GitHub Action | ✅ Advanced templates |
| Policy library | ❌ | ✅ Pre-built policies |
| **Performance** | | |
| Validation speed | ✅ ~40ms | ✅ ~40ms |
| Concurrent validations | ✅ 1 at a time | ✅ Parallel processing |
| Caching | ❌ | ✅ Policy/result cache |
| Rate limiting | ❌ | ✅ Configurable limits |

## Feature Deep Dives

### 1. Attestations (Signing)

#### OSS Tier

**Capabilities:**
- Sign validation results with local Ed25519 keys
- Verify signatures with trusted public keys
- Basic signature policy (allowed_signers list)

**Use cases:**
- Open source projects proving spec provenance
- Small teams establishing trust
- CI/CD signature verification

**Limitations:**
- Manual key management
- No automated rotation
- Basic trust levels only

#### Enterprise Tier

**Additional capabilities:**
- **HSM support**: Store private keys in hardware security modules
- **Automated rotation**: Scheduled key rotation with policy updates
- **Strict trust level**: Require Rekor inclusion, fresh timestamps
- **Key approval workflows**: Multi-party approval for key generation

**Use cases:**
- High-security environments (finance, healthcare)
- Compliance requirements (PCI-DSS, FedRAMP)
- Large organizations with key management policies

### 2. Policy Gates

#### OSS Tier

**Static policies (YAML/JSON):**

```yaml
# policy.yaml
allow_rules:
  - "OAS31.STRUCT.**"
block_rules:
  - "OAS31.TAG.*"
min_severity: error
```

**Capabilities:**
- Rule filtering (allow/block patterns)
- Severity tuning (WARN → ERROR)
- Minimum severity thresholds

**Limitations:**
- No conditional logic
- No external data
- No policy composition

#### Enterprise Tier (OPA/Rego)

**Dynamic policies (Rego):**

```rego
package oas_verify

allow {
    input.attestation.signed
    input.attestation.signer_email in data.approved_signers[production]
    not input.diff.has_breaking_changes
    input.environment.tier == "production"
}
```

**Additional capabilities:**
- **Conditional logic**: If/else, complex boolean expressions
- **External data**: Load approved signers, teams, compliance rules
- **Policy composition**: Reusable policy libraries
- **Policy testing**: OPA test framework
- **Decision provenance**: Why was this allowed/blocked?

**Use cases:**
- "No breaking changes without VP approval"
- "Payment API changes require platform team review"
- "PII endpoints must have security schemes"

### 3. Audit Logs

#### OSS Tier

**No audit logging** - Validation results are ephemeral

#### Enterprise Tier

**Tamper-evident audit logs:**

```json
{
  "event_id": "evt_1a2b3c4d...",
  "timestamp": 1736123456,
  "type": "validation",
  "prev_hash": "sha256:000...0",
  "this_hash": "sha256:abc123...",
  "spec": { "fingerprint": "sha256:def..." },
  "validation": { "outcome": "PASS" },
  "attestation": { "signer_email": "alice@example.com" },
  "policy_decision": { "decision": "allow" }
}
```

**Capabilities:**
- **Hash chain integrity**: Blockchain-like tamper detection
- **Rich querying**: By spec, signer, outcome, time range
- **Log export**: JSON export for external analysis
- **Automatic rotation**: 100MB files, gzip compression
- **Integrity verification**: `--verify-integrity` flag

**Use cases:**
- SOC 2 / ISO 27001 audit trails
- Forensic analysis ("who changed this spec?")
- Compliance reporting

### 4. Access Control (RBAC)

#### OSS Tier

**No RBAC** - Anyone with key can sign

#### Enterprise Tier

**Role-based access control:**

```yaml
# rbac-policy.yaml
roles:
  admin:
    permissions: [sign, validate, verify, approve_policy, manage_keys]
    users: [alice@example.com]
  contributor:
    permissions: [validate]
    teams: [backend, frontend]
  auditor:
    permissions: [read_logs, verify_integrity]
    users: [compliance@example.com]
```

**Capabilities:**
- **Role definitions**: admin, contributor, auditor
- **Permission enforcement**: sign, validate, verify, approve
- **Team mapping**: Email/domain-based groups
- **SSO integration**: OIDC/SAML identity providers

**Use cases:**
- "Only admins can sign production specs"
- "Contributors can validate but not sign"
- "Auditors read-only access to logs"

### 5. Rekor Integration (Transparency Log)

#### OSS Tier

**No Rekor** - Local verification only

#### Enterprise Tier

**Optional Rekor integration:**

```yaml
# signature-policy.yaml
rekor_log_integration:
  enabled: true
  log_server: "https://rekor.sigstore.dev"
  require_inclusion_proof: true
  max_entry_age_seconds: 86400  # 24 hours
```

**Capabilities:**
- **Immutable log**: Signatures recorded in append-only log
- **Inclusion proofs**: Merkle tree verification
- **Freshness checks**: Detect backdated signatures
- **Custom endpoints**: Private Rekor instances

**Use cases:**
- Detecting fraudulent signatures
- Proving signature age (non-repudiation)
- Compliance transparency requirements

### 6. SBOM Generation

#### OSS Tier

**Basic SPDX:**

```json
{
  "spdxVersion": "SPDX-2.3",
  "name": "openapi.yaml",
  "dependencies": [
    { "name": "common.yaml", "fingerprint": "sha256:abc..." }
  ]
}
```

**Capabilities:**
- Basic $ref chain tracking
- SPDX format (JSON)
- Fingerprint-based dependency IDs

**Limitations:**
- No version metadata
- No license information
- No vulnerability scanning

#### Enterprise Tier

**Advanced SBOM:**

```json
{
  "spdxVersion": "SPDX-2.3",
  "dependencies": [
    {
      "name": "common.yaml",
      "version": "2.1.0",
      "fingerprint": "sha256:abc...",
      "license": "Apache-2.0",
      "supplier": "Acme Corp",
      "downloadLocation": "https://specs.acme.com/common.yaml",
      "externalRefs": [
        { "type": "cpe23Type", "locator": "cpe:2.3:a:acme:common:2.1.0:*:*:*:*:*:*:*" }
      ],
      "vulnerabilities": [
        { "cve": "CVE-2025-12345", "severity": "HIGH" }
      ]
    }
  ]
}
```

**Additional capabilities:**
- **Version metadata**: Track spec versions
- **License information**: SPDX license IDs
- **External references**: CPE, PURL, SWHID
- **Vulnerability data**: CVE links, severity scores
- **CycloneDX format**: Alternative to SPDX

**Use cases:**
- Supply chain security assessments
- License compliance reporting
- Vulnerability management

### 7. Compliance Support

#### OSS Tier

**Partial compliance support:**
- ✅ Attestations provide provenance
- ✅ Fingerprints detect tampering
- ⚠️ No audit trails (manual log review)
- ❌ No SOC 2 reporting
- ❌ No PCI-DSS audit logs
- ❌ No FedRAMP support

#### Enterprise Tier

**Full compliance support:**

| Compliance Standard | OSS | Enterprise |
|---------------------|-----|------------|
| **SOC 2** | ⚠️ Partial | ✅ Full |
| Audit trails | ❌ | ✅ |
| Access control | ❌ | ✅ RBAC |
| Change management | ⚠️ | ✅ |
| Incident response | ❌ | ✅ |
| **PCI-DSS** | ⚠️ Partial | ✅ Full |
| Audit log retention | ❌ | ✅ 1+ years |
| Immutable logs | ❌ | ✅ Hash chain |
| Role-based access | ❌ | ✅ |
| Cryptographic integrity | ✅ | ✅ |
| **FedRAMP** | ❌ | ✅ Full |
| FIPS 140-2 crypto | ❌ | ✅ ECDSA/P-256 |
| Audit logging | ❌ | ✅ |
| Continuous monitoring | ❌ | ✅ |

## Pricing (Indicative)

**OSS Tier**: Free (Apache 2.0 licensed)

**Enterprise Tier**: Pricing based on:
- Number of users/teams
- Validation volume (per month)
- Support tier (Standard/Premium)
- Compliance requirements (SOC 2, PCI-DSS, FedRAMP)

**Example pricing** (subject to change):
- **Team**: $99/month (up to 10 users, 10K validations/month)
- **Business**: $499/month (up to 50 users, 100K validations/month)
- **Enterprise**: Custom (unlimited users, dedicated support, on-premise option)

## Migration Path: OSS → Enterprise

### Step 1: Evaluate Current Needs

**Stay on OSS if:**
- Small team (<5 users)
- Basic validation requirements
- No compliance mandates
- Occasional spec validation

**Upgrade to Enterprise if:**
- Multiple teams sharing specs
- Regulatory compliance (SOC 2, PCI-DSS)
- Need for audit trails
- Complex policy requirements

### Step 2: Trial Enterprise Features

**30-day trial includes:**
- All enterprise features enabled
- Onboarding support
- Policy template library
- Training resources

### Step 3: Gradual Migration

**Week 1-2: Attestations**
- Enable signing for all specs
- Distribute public keys to team
- Configure signature policies

**Week 3-4: Policy Gates**
- Migrate static policies to OPA
- Test policy evaluation in dev
- Deploy to production CI

**Week 5-6: Audit Logs**
- Enable audit logging
- Verify integrity weekly
- Set up log archiving

**Week 7-8: RBAC**
- Define roles and permissions
- Map users to roles
- Test permission enforcement

### Step 4: Go-Live

**Pre-launch checklist:**
- ✅ All specs signed and verified
- ✅ Policies tested and approved
- ✅ Audit logs configured and verified
- ✅ RBAC roles defined and assigned
- ✅ Team trained on new workflows
- ✅ Compliance requirements documented

## Feature Requests

**OSS users can request enterprise features:**
- Submit GitHub Issue with `enterprise-request` label
- Describe use case and compliance requirements
- Community feedback influences prioritization

**Enterprise customers can request custom features:**
- Contact support channel
- Priority consideration based on:
  - Number of customers requesting
  - Strategic alignment
  - Technical feasibility
  - Development capacity

## FAQ

**Q: Can I use enterprise features for open source projects?**

A: Enterprise features require a commercial license. For open source projects, we offer:
- Free attestations (OSS tier)
- Community support
- Feature requests via GitHub Issues

**Q: What happens if I cancel my enterprise subscription?**

A: You retain:
- Access to OSS tier features (attestations, validation)
- Your signed specs and audit logs
- Export your data for migration

You lose:
- OPA policy evaluation
- Audit log querying
- RBAC enforcement
- Priority support

**Q: Can I host oas-verify on-premises?**

A: Enterprise tier offers:
- Self-hosted option (additional cost)
- Docker/container deployment
- Kubernetes helm charts
- On-premise support contract

**Q: How does pricing work for non-profits/academic?**

A: We offer:
- 50% discount for registered non-profits
- Free enterprise tier for academic research
- Contact us for details

**Q: What's the difference between "strict" trust level and Rekor integration?**

A:
- **Strict trust level**: Local verification only, requires fresh timestamps and exact fingerprints
- **Rekor integration**: Optional transparency log, provides cryptographic proof of signature age and inclusion

**Q: Can I use my own signing infrastructure (HSM, KMS)?**

A: Enterprise tier supports:
- HSM integration (PKCS#11)
- Cloud KMS (AWS KMS, Azure Key Vault, GCP KMS)
- Custom signing workflows via API

## Contact

**For enterprise inquiries:**
- Email: enterprise@oas-verify.dev (placeholder)
- Website: https://oas-verify.dev/enterprise (placeholder)
- Documentation: https://docs.oas-verify.dev/enterprise (placeholder)

**For OSS support:**
- GitHub Issues: https://github.com/oas-verify/oas-verify/issues
- GitHub Discussions: https://github.com/oas-verify/oas-verify/discussions
- Documentation: https://docs.oas-verify.dev

---

**Last updated**: 2026-01-06
**Version**: 0.1.0
**Maintainer**: OAS Verify Contributors
