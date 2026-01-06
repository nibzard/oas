# RFC: Phase 3 - Attestations and Signing

**Version:** 0.1 (Draft)
**Date:** 2026-01-06
**Status:** Proposed
**Related Tasks:** 14A-1, 14A-2

## Abstract

This RFC specifies the attestation format and signing strategy for oas-verify Phase 3, enabling cryptographic provenance for OpenAPI validation results. The design uses DSSE (Developer Signing Service Envelope) with local Ed25519 keypair signing, maintaining the project's offline-first and deterministic principles.

## 1. Motivation

### 1.1 Why Attestations Matter

OpenAPI documents are critical infrastructure:
- APIs define contract between services
- Breaking changes cause production incidents
- Compliance requires audit trails
- AI agents need verified tool definitions

Attestations provide:
1. **Provenance**: Who validated this spec?
2. **Integrity**: Has the spec been tampered with?
3. **Timing**: When was this validated?
4. **Policy linkage**: Does this meet org requirements?

### 1.2 Project Alignment

- **Offline-first**: Local keys, no network required for signing
- **Deterministic**: Same input produces identical attestation hash
- **OSS-friendly**: Uses standard DSSE format, verifiable by sigstore CLI
- **Enterprise-ready**: Foundation for RBAC, audit logs, policy gates

## 2. Design Decisions

### 2.1 Attestation Format: DSSE

**Decision:** Use DSSE (Developer Signing Service Envelope)

**Rationale:**
1. **Industry standard**: Sigstore project, widely adopted
2. **Simple structure**: JSON envelope with clear payload/signature separation
3. **Tooling available**: `cosign verify-attestation`, Go/Python/Rust libraries
4. **Extensible**: Payload type allows custom schemas
5. **Privacy**: Signatures only, no certificate transparency requirements

**DSSE Structure:**
```json
{
  "payloadType": "application/vnd.oas-verify.validation-report+json",
  "payload": "<base64-encoded validation report>",
  "signatures": [
    {
      "keyid": "<optional key identifier>",
      "sig": "<base64 Ed25519 signature>"
    }
  ]
}
```

### 2.2 Signing Key Strategy: Local Ed25519 Keypair

**Decision:** Local Ed25519 keypair (NOT Keyless)

**Rationale for Local Keypair:**
1. **Offline-first**: No dependency on Fulcio/PKI infrastructure
2. **Simplicity**: Single file to manage, no certificate chains
3. **Performance**: No network round-trips for signing
4. **Determinism**: Same input + key = identical signature

**Rationale Against Keyless:**
1. **Requires network**: Fulcio certificates need online CA
2. **Breaks offline guarantees**: Violates project principle
3. **Complexity**: OIDC tokens, certificate chains, expiration
4. **Not portable**: Requires Sigstore infrastructure

**Key Format:** Ed25519 (RFC 8032)
- 32-byte private seed
- 32-byte public key
- 64-byte signatures
- Single-file format (same as SSH Ed25519 keys)

### 2.3 Key Storage: PEM-encoded Files

**Format:**
```
-----BEGIN OAS VERIFY PRIVATE KEY-----
<base64 Ed25519 seed>
-----END OAS VERIFY PRIVATE KEY-----
```

**Default location:** `~/.oas-verify/signing-key.pem`
**Permission requirement:** `0600` (user read/write only)

## 3. Payload Schema

The attestation payload contains:
1. Validation report (pass/fail + issues)
2. Document fingerprint (SHA-256)
3. Tool metadata (version, suite version)
4. Timestamp (Unix epoch)
5. Optional policy metadata

### 3.1 JSON Schema

**Schema file:** [`docs/attestation-schema.json`](attestation-schema.json)

**Example:** [`docs/attestation-example.json`](attestation-example.json)

The schema is defined as a standalone JSON Schema file following Draft 2020-12 specification:
- `$id`: `https://oas-verify.org/schemas/attestation-v0.1.0.json`
- Version: `0.1.0` (semver for schema evolution)
- 6 required fields: `version`, `tool`, `tool_version`, `timestamp`, `validation_report`, `fingerprint`
- 5 definitions: `validation_report`, `validation_issue`, `fingerprint`, `operation_fingerprint`, `policy_metadata`

### 3.2 Schema Structure

#### Top-level fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `version` | string | Yes | Attestation schema version (semver) |
| `tool` | string | Yes | Must be `"oas-verify"` |
| `tool_version` | string | Yes | oas-verify release version |
| `suite_version` | string | No | Torture Suite version |
| `timestamp` | integer | Yes | Unix epoch seconds |
| `subject` | string | No | Document URI/filename |
| `validation_report` | object | Yes | Validation results |
| `fingerprint` | object | Yes | Document fingerprint |
| `policy` | object | No | Policy evaluation results |

#### Validation report

| Field | Type | Description |
|-------|------|-------------|
| `outcome` | PASS|FAIL | Overall validation outcome |
| `oas_version` | 3.0\|3.1\|3.2 | OpenAPI version |
| `summary` | object | Counts by severity (total, error, warn, info) |
| `issues` | array | List of validation issues |

#### Validation issue

| Field | Type | Description |
|-------|------|-------------|
| `code` | string | Rule ID (e.g., `OAS31.STRUCT.MISSING_INFO`) |
| `severity` | ERROR\|WARN\|INFO | Severity level |
| `json_pointer` | string | RFC 6901 JSON Pointer |
| `message` | string | Human-readable description |
| `spec_ref` | string (optional) | OpenAPI spec reference |

#### Fingerprint

| Field | Type | Description |
|-------|------|-------------|
| `sha256` | string (64 hex chars) | SHA-256 of canonical document |
| `surface_sha256` | string (64 hex chars) | SHA-256 excluding descriptions/examples |
| `byte_length` | integer (optional) | Canonical JSON size in bytes |
| `operations` | object | Per-operation hashes |

#### Operation fingerprint

| Field | Type | Description |
|-------|------|-------------|
| `sha256` | string (64 hex chars) | Operation SHA-256 |
| `method` | HTTP method | GET, POST, etc. |
| `path` | string | Path template |

#### Policy metadata (optional)

| Field | Type | Description |
|-------|------|-------------|
| `policy_version` | string | Policy version |
| `policy_id` | string | Policy identifier |
| `decision` | allow\|deny | Policy decision |
| `rules_evaluated` | integer | Number of rules checked |
| `rules_passed` | integer | Rules that passed |
| `rules_failed` | integer | Rules that failed |
| `violations` | array | Policy violations |

## 4. CLI Interface

### 4.1 New Commands and Flags

```bash
# Generate signing key (one-time setup)
oas-verify gen-key [--output <path>]

# Sign after validation
oas-verify verify openapi.yaml --sign [--key <path>] [--output <path>]

# Verify attestation
oas-verify verify-attestation openapi.yaml.sigstore [--key <path>]

# Extract payload from attestation
oas-verify extract-attestation openapi.yaml.sigstore [--output <path>]
```

### 4.2 Output Files

| Flag | Output | Description |
|------|--------|-------------|
| `--sign` | `openapi.yaml.sigstore` | DSSE envelope (JSON) |
| `--sign --output attestation.json` | `attestation.json` | Custom output path |

## 5. Verification Workflow

### 5.1 Signing (Creation)

1. Parse OpenAPI document
2. Run validation pipeline
3. Generate fingerprint (canonical SHA-256)
4. Create attestation payload
5. Sign payload with Ed25519 private key
6. Wrap in DSSE envelope
7. Write `.sigstore` file

### 5.2 Verification (Checking)

1. Load DSSE envelope
2. Decode base64 payload
3. Verify signature with Ed25519 public key
4. Parse payload JSON
5. **Optional**: Compare fingerprint to current document
6. **Optional**: Re-run validation and compare results

### 5.3 Key Distribution

**Public key distribution:**
- Ship public key with release artifacts
- Document public key in README
- Allow key pinning via config file
- Support multiple trusted keys (allowlist)

## 6. Security Considerations

### 6.1 Key Management

**Private key protection:**
- File permissions: `0600` (user-only)
- Environment variable override: `OAS_VERIFY_KEY`
- No key logging in debug output
- Clear key from memory after use (when possible)

**Key rotation:**
- Versioned key files: `signing-key-v1.pem`, `signing-key-v2.pem`
- Allowlist supports multiple key versions
- Attestations include `keyid` field

### 6.2 Threat Model

| Threat | Mitigation |
|--------|------------|
| Private key theft | File permissions, no network transmission |
| Signature forgery | Ed25519 cryptographic security |
| Replay attacks | Timestamp in payload |
| Tampering | Fingerprint in signed payload |
| Key compromise | Key rotation, key revocation in allowlist |

### 6.3 Trust Model

```
[Trusted Key] → [Valid Signature] → [Unmodified Payload] → [Trusted Attestation]
```

**Trust anchor**: Public key in `~/.oas-verify/trusted-keys/` or specified via `--trusted-key`

**Rekor integration (future, optional)**:
- OSS tier: Local verification only
- Enterprise tier: Optional Rekor log upload
- Reasoning: Rekor requires network, violates offline-first

## 7. Implementation Tasks

### 7.1 Phase 3A: Core Signing (OSS)

- [x] 14A-1: **COMPLETE** - Attestation format and signing strategy decision (RFC)
- [x] 14A-2: **COMPLETE** - Attestation JSON schema defined (standalone schema + example)
- [ ] 14A-3: Implement `--sign` flag
- [ ] 14A-4: Implement signing logic (Ed25519)
- [ ] 14A-5: Implement `--verify-attestation` flag
- [ ] 14A-6: Add integration tests (sign → verify round-trip)

### 7.2 Phase 3B: SBOM Generation (OSS)

- [ ] 14B-1: Define SBOM schema
- [ ] 14B-2: Implement `--sbom` flag (SPDX/CycloneDX)
- [ ] 14B-3: Implement $ref chain extraction
- [ ] 14B-4: Add dependency metadata capture

### 7.3 Phase 3C: Policy Gates (OSS)

- [x] 14C-1: **COMPLETE** - Define policy schema for signature requirements
- [ ] 14C-2: Implement `--require-signature` flag
- [ ] 14C-3: Implement `--allowed-signers` flag
- [ ] 14C-4: Add GitHub Action policy enforcement

#### 14C-1: Signature Policy Schema

**Status**: Complete (2026-01-06)

**Schema Document**: [`docs/signature-policy-schema.json`](signature-policy-schema.json)

**Example Policies**:
- [`docs/examples/signature-policy-none.yaml`](examples/signature-policy-none.yaml) - No trust requirements (dev/testing)
- [`docs/examples/signature-policy-standard.yaml`](examples/signature-policy-standard.yaml) - Standard trust (production)
- [`docs/examples/signature-policy-strict.yaml`](examples/signature-policy-strict.yaml) - Strict trust (high-security)
- [`docs/examples/signature-policy-compliance.yaml`](examples/signature-policy-compliance.yaml) - Compliance/audit requirements

**Schema Fields**:

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `version` | string | Yes | Policy schema version (semver) |
| `trust_level` | enum | Yes | Minimum trust tier: `none`, `standard`, `strict` |
| `allowed_signers` | array | No | Trusted public keys/email identities |
| `key_expiration` | object | No | Key expiration enforcement settings |
| `rekor_log_integration` | object | No | Rekor transparency log settings |
| `timestamp_checks` | object | No | Timestamp validation settings |
| `fingerprint_checks` | object | No | Document fingerprint validation |
| `validation_outcome` | object | No | Required validation outcome |
| `revocation` | object | No | Key revocation settings |

**Trust Levels**:

| Level | Description |
|-------|-------------|
| `none` | Accept any valid signature (dev/testing) |
| `standard` | Require signature from trusted signer, basic validation |
| `strict` | Require Rekor inclusion, fresh timestamps, exact fingerprints |

**Allowed Signers**:

```yaml
allowed_signers:
  # Email-based identity
  - identity: "alice@example.com"
    email: "alice@example.com"
    name: "Alice Engineer"
    roles: [admin]

  # Public key fingerprint (64 hex chars)
  - identity: "d4a5e6f7890123456789012345678901234567890123456789012345678901234"
    public_key: "-----BEGIN OAS VERIFY PUBLIC KEY-----\n..."
    roles: [contributor]
```

**Key Expiration**:

```yaml
key_expiration:
  enabled: true
  max_age_days: 365
  grace_period_days: 30
```

**Rekor Integration** (enterprise tier):

```yaml
rekor_log_integration:
  enabled: true
  log_server: "https://rekor.sigstore.dev"
  require_inclusion_proof: true
```

**Validation Outcome**:

```yaml
validation_outcome:
  require_pass: true
  allow_errors: false
  max_severity: "INFO"
```

## 8. Alternatives Considered

### 8.1 Sigstore Keyless (Rejected)

**Pros:**
- Identity-based (email, OIDC)
- No private key management

**Cons:**
- Requires network (Fulcio, Rekor)
- Breaks offline-first principle
- Complex certificate chains
- Not suitable for air-gapped environments

**Decision:** Rejected for OSS tier. May add as optional enterprise feature later.

### 8.2 PGP/GnuPG (Rejected)

**Pros:**
- Well-established standard
- Key distribution via keyservers

**Cons:**
- Complex key format
- Heavy dependencies (GnuPG)
- Poor library support in Rust
- UX issues for developers

**Decision:** Rejected due to complexity and poor Rust ecosystem.

### 8.3 JWT (Rejected)

**Pros:**
- Standard format (RFC 7519)
- Widely supported

**Cons:**
- Designed for tokens, not attestations
- No standardized payload schema
- Too flexible (security risk)

**Decision:** Rejected. DSSE is better suited for software supply chain.

### 8.4 Simple Detached Signature (Rejected)

**Pros:**
- Simplest possible design
- Minimal dependencies

**Cons:**
- No metadata in signature
- Hard to extend
- No standard format

**Decision:** Rejected. DSSE provides better structure and tooling.

## 9. Open Questions

1. **Key format**: Should we use SSH key format or custom PEM headers?
   - **Recommendation**: Custom headers for clarity ("OAS VERIFY PRIVATE KEY")

2. **Key derivation**: Support deriving keys from passphrase?
   - **Recommendation**: No, adds complexity. Use encrypted file systems if needed.

3. **Multiple signatures**: Support signing with multiple keys?
   - **Recommendation**: Yes, DSSE `signatures` array supports this.

4. **Rekor integration**: Should Rekor be required or optional?
   - **Recommendation**: Optional for enterprise, never required for OSS.

## 10. Acceptance Criteria

14A-1 is complete when:
1. ✅ DSSE envelope format documented
2. ✅ Ed25519 keypair strategy decided
3. ✅ Attestation JSON schema defined
4. ✅ Security considerations documented
5. ✅ Alternatives analysis documented
6. ✅ Implementation tasks identified

## 11. References

- [DSSE Specification](https://github.com/secure-systems-lab/dsse)
- [Sigstore](https://www.sigstore.dev/)
- [Ed25519: RFC 8032](https://datatracker.ietf.org/doc/html/rfc8032)
- [SLSA Provenance](https://slsa.dev/provenance/v0.2)
- [in-toto Attestations](https://github.com/in-toto/attestation)
