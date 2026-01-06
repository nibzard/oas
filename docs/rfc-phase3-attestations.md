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

### 3.1 Complete Attestation Payload Schema

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OAS Verify Attestation Payload",
  "type": "object",
  "required": [
    "version",
    "tool",
    "tool_version",
    "timestamp",
    "validation_report",
    "fingerprint"
  ],
  "properties": {
    "version": {
      "type": "string",
      "description": "Attestation schema version (semver)"
    },
    "tool": {
      "type": "string",
      "const": "oas-verify"
    },
    "tool_version": {
      "type": "string",
      "description": "oas-verify release version"
    },
    "suite_version": {
      "type": "string",
      "description": "Torture Suite version (if available)"
    },
    "timestamp": {
      "type": "integer",
      "description": "Unix epoch seconds"
    },
    "validation_report": {
      "$ref": "#/$defs/validation_report"
    },
    "fingerprint": {
      "$ref": "#/$defs/fingerprint"
    },
    "policy": {
      "$ref": "#/$defs/policy_metadata",
      "description": "Optional policy evaluation results"
    },
    "subject": {
      "type": "string",
      "description": "Subject identifier (e.g., document URI or filename)"
    }
  },
  "$defs": {
    "validation_report": {
      "type": "object",
      "required": ["outcome", "oas_version"],
      "properties": {
        "outcome": {
          "type": "string",
          "enum": ["PASS", "FAIL"]
        },
        "oas_version": {
          "type": "string",
          "enum": ["3.0", "3.1", "3.2"]
        },
        "summary": {
          "type": "object",
          "properties": {
            "total": {"type": "integer"},
            "error": {"type": "integer"},
            "warn": {"type": "integer"},
            "info": {"type": "integer"}
          }
        },
        "issues": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "code": {"type": "string"},
              "severity": {"type": "string", "enum": ["ERROR", "WARN", "INFO"]},
              "json_pointer": {"type": "string"},
              "message": {"type": "string"}
            }
          }
        }
      }
    },
    "fingerprint": {
      "type": "object",
      "required": ["sha256", "surface_sha256"],
      "properties": {
        "sha256": {
          "type": "string",
          "description": "SHA-256 of canonical document"
        },
        "surface_sha256": {
          "type": "string",
          "description": "SHA-256 of surface (excludes descriptions/examples)"
        },
        "operations": {
          "type": "object",
          "description": "Per-operation hashes",
          "additionalProperties": {
            "type": "object",
            "properties": {
              "sha256": {"type": "string"},
              "method": {"type": "string"},
              "path": {"type": "string"}
            }
          }
        }
      }
    },
    "policy_metadata": {
      "type": "object",
      "properties": {
        "policy_version": {"type": "string"},
        "policy_id": {"type": "string"},
        "decision": {"type": "string", "enum": ["allow", "deny"]},
        "rules_evaluated": {"type": "integer"}
      }
    }
  }
}
```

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

- [ ] 14A-1: **COMPLETE** (This RFC)
- [ ] 14A-2: Define attestation JSON schema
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

- [ ] 14C-1: Define policy schema
- [ ] 14C-2: Implement `--require-signature` flag
- [ ] 14C-3: Implement `--allowed-signers` flag
- [ ] 14C-4: Add GitHub Action policy enforcement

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
