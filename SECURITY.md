# Security Policy

## Default Stance: Offline-by-Default

oas-verify is designed to be **offline-by-default**. Network access is disabled unless explicitly enabled by the user.

This is a security-first design choice:
- Prevents SSRF (Server-Side Request Forgery) attacks
- Ensures reproducible validation (no external dependencies)
- Protects private internal networks from accidental exposure
- Makes audit trails deterministic

## Network Access

### Default Behavior

```
# These will FAIL by default if they attempt network access:
openapi: 3.1.0
components:
  schemas:
    RemoteSchema:
      $ref: https://example.com/schema.yaml  # BLOCKED by default
```

**Error code**: `OAS31.TOOL.REMOTE_REF_BLOCKED`

### Enabling Remote $ref

Remote `$ref` resolution requires explicit opt-in:

```bash
# Allow specific patterns (recommended)
oas-verify verify openapi.yaml --allow-remote-ref "https://example.com/*"
oas-verify verify openapi.yaml --allow-remote-ref "https://*.github.com/*"

# Allow all HTTPS (not recommended for production)
oas-verify verify openapi.yaml --allow-remote-ref "https://*"
```

**Pattern matching**:
- `*` matches any sequence of characters
- Only URL patterns are supported (no regex)
- Patterns are matched against the full ref URL

### SSRF Protections

When remote refs are enabled:

| Protection | Default | Configurable |
|------------|---------|--------------|
| Block private IP ranges | ✓ Yes | No |
| Block localhost/127.0.0.1 | ✓ Yes | No |
| Block link-local (169.254.0.0/16) | ✓ Yes | No |
| Block file:// protocol | ✓ Yes | No |
| HTTP(S) only | ✓ Yes | No |

**Blocked IP ranges** (always, even with allowlist):
- `127.0.0.0/8` (loopback)
- `10.0.0.0/8` (private Class A)
- `172.16.0.0/12` (private Class B)
- `192.168.0.0/16` (private Class C)
- `169.254.0.0/16` (link-local)
- `::1/128` (IPv6 loopback)
- `fc00::/7` (IPv6 private)
- `fe80::/10` (IPv6 link-local)

## Resource Bounds

oas-verify enforces resource limits to prevent DoS:

### Default Limits

| Resource | Default | Flag |
|----------|---------|------|
| Max document size | 10 MB | `--max-bytes` |
| Max $ref depth | 10 | `--max-ref-depth` |
| Max $ref count | 1000 | `--max-ref-count` |

### Example: Adjusting Limits

```bash
# Allow larger documents
oas-verify verify openapi.yaml --max-bytes 52428800  # 50 MB

# Allow deeper ref chains
oas-verify verify openapi.yaml --max-ref-depth 20

# Allow more ref resolutions
oas-verify verify openapi.yaml --max-ref-count 5000
```

## $ref Cycle Detection

oas-verify detects and prevents infinite `$ref` cycles:

```
# This cycle is detected:
# schema1.yaml: $ref: "#/definitions/schema2"
# schema2.yaml: $ref: "#/definitions/schema1"
```

**Error code**: `OAS31.REF.CYCLE_DETECTED`

Cycle detection:
- Tracks visited refs in a stack
- Reports the full cycle path for debugging
- Fails immediately when a cycle is detected

## Security Considerations for Integrations

### GitHub Actions

When using the GitHub Action:
- Use `allow_remote_ref` input sparingly
- Pin specific domains rather than wildcards
- Audit remote ref URLs in PRs

### CI/CD Pipelines

- Run validation before deployment gates
- Fail builds on ERROR-level issues
- Consider `--strict` mode (WARN → FAIL)
- Store fingerprints for drift detection

### Local Development

- Default offline mode is safe for air-gapped environments
- Use `--allow-remote-ref` only for trusted sources
- Consider committing canonicalized specs for reproducibility

## Vulnerability Disclosure

If you discover a security vulnerability:

1. **Do NOT** open a public issue
2. Email: security@oas-verify.dev (placeholder)
3. Include: reproduction steps, impact assessment, suggested fix
4. We will respond within 7 days with a remediation plan
5. Coordinated disclosure will be agreed upon before public release

## Security Updates

- Security advisories will be published in GitHub Security Advisories
- Critical vulnerabilities will trigger patch releases within 48 hours
- Dependabot is enabled for dependency tracking

## Phase 3: Attestation Security Model

Phase 3 adds cryptographic attestations and enterprise security features. This section documents the security model for signing, key management, and audit trails.

### Attestations Overview

**What is an attestation?**

An attestation is a cryptographic proof (signature) over validation results, providing:
- **Provenance**: Who validated this spec?
- **Integrity**: Has the spec or validation result been tampered with?
- **Timing**: When was this validated?
- **Linkability**: Attestations can be linked to policies and audit logs

**Format**: DSSE (Developer Signing Service Envelope) - Same format used by Sigstore

**Algorithm**: Ed25519 (RFC 8032) - Modern elliptic curve cryptography

### Key Management

#### Key Generation

**Command**:
```bash
oas-verify gen-key [--output <path>]
```

**Output**:
- Private key: `~/.oas-verify/signing-key.pem` (default)
- Public key: `~/.oas-verify/signing-key.pub`
- Public key fingerprint: SHA-256 hash (for distribution)

**Key format**: PEM-encoded Ed25519

```
-----BEGIN OAS VERIFY PRIVATE KEY-----
MC4CAQAwBQYDK2VwBCIEIEC4hj9Vk2fLQ0f+dX4sXR1E3XxPvFJGsL9P4VTQV8c3
-----END OAS VERIFY PRIVATE KEY-----
```

#### Key Storage Security

**File permissions**:
- Private keys: `0600` (user read/write only) - enforced by oas-verify
- Public keys: `0644` (world-readable)

**Recommended practices**:
1. Store private keys on encrypted filesystems
2. Use hardware security modules (HSMs) for high-security environments
3. Never commit private keys to git repositories
4. Rotate keys annually or after compromise
5. Document public key fingerprints in README files

**Environment variable override**:
```bash
export OAS_VERIFY_KEY=/secure/path/to/key.pem
oas-verify verify openapi.yaml --sign
```

#### Key Distribution

**Public key distribution methods**:

1. **Git repository** (recommended for open source):
   ```bash
   # Commit public key to repo
   cp ~/.oas-verify/signing-key.pub ./trusted-keys/
   git add trusted-keys/signing-key.pub
   git commit -m "Add trusted signing key"
   ```

2. **README documentation**:
   ```markdown
   ## Signing Keys

   Our API specs are signed by:
   - Alice Engineer (SHA256:d4a5e6f7...) - Backend team
   - Bob Architect (SHA256:abc123...) - Platform team
   ```

3. **CI/CD secrets** (for verification):
   ```yaml
   - uses: oas-verify/actions@v1
     with:
       trusted-key: ${{ secrets.TRUSTED_PUBLIC_KEY }}
   ```

4. **Signature policy files**:
   ```yaml
   # signature-policy.yaml
   allowed_signers:
     - identity: "SHA256:d4a5e6f7..."
       public_key: "-----BEGIN OAS VERIFY PUBLIC KEY-----\n..."
   ```

#### Key Rotation

**Scenario**: Periodic rotation or after key compromise

**Step-by-step rotation**:

1. Generate new key:
   ```bash
   oas-verify gen-key --output signing-key-v2.pem
   ```

2. Update policy to allow both keys (grace period):
   ```yaml
   allowed_signers:
     - identity: "SHA256:old-key-fingerprint..."
       public_key: "..."
     - identity: "SHA256:new-key-fingerprint..."
       public_key: "..."
   ```

3. Re-sign all specs with new key:
   ```bash
   find . -name "openapi.yaml" -exec \
     oas-verify verify {} --sign --key signing-key-v2.pem \;
   ```

4. Commit new attestations:
   ```bash
   git add "**/*.sigstore"
   git commit -m "Rotate to v2 signing key"
   ```

5. After verification period (e.g., 30 days), remove old key from policy

**Recommended rotation frequency**:
- Standard environment: Annually
- High-security: Quarterly
- After compromise: Immediately

### Signature Verification

#### Verification Process

```
┌─────────────────────────────────────────────────────────────┐
│  1. Load DSSE envelope (.sigstore file)                      │
└────────────────────┬────────────────────────────────────────┘
                     │
                     v
┌─────────────────────────────────────────────────────────────┐
│  2. Decode base64 payload                                    │
└────────────────────┬────────────────────────────────────────┘
                     │
                     v
┌─────────────────────────────────────────────────────────────┐
│  3. Verify signature with trusted public key                 │
│     - Ed25519 verify(payload, signature, public_key)         │
└────────────────────┬────────────────────────────────────────┘
                     │
                     v
┌─────────────────────────────────────────────────────────────┐
│  4. Parse attestation payload JSON                           │
└────────────────────┬────────────────────────────────────────┘
                     │
                     v
┌─────────────────────────────────────────────────────────────┐
│  5. Optional: Compare fingerprint to current document        │
│     - SHA-256(spec) == attestation.fingerprint.sha256        │
└────────────────────┬────────────────────────────────────────┘
                     │
                     v
┌─────────────────────────────────────────────────────────────┐
│  6. Optional: Re-run validation and compare results          │
└─────────────────────────────────────────────────────────────┘
```

#### CLI Commands

```bash
# Basic verification
oas-verify verify-attestation openapi.yaml.sigstore

# Verify spec matches attestation
oas-verify verify-attestation openapi.yaml.sigstore --spec openapi.yaml

# Verify with specific trusted key
oas-verify verify-attestation openapi.yaml.sigstore \
  --trusted-key ./trusted-keys/alice.pub

# Verify with policy (check signer is allowed)
oas-verify verify openapi.yaml \
  --attestation openapi.yaml.sigstore \
  --allowed-signers signature-policy.yaml
```

#### Exit Codes

| Code | Meaning |
|------|---------|
| 0 | Valid signature |
| 1 | Invalid signature or spec mismatch |
| 2 | File/IO error |

### Trust Anchors

#### Trust Model

```
[Trusted Public Key]
       ↓
[Valid Signature]
       ↓
[Unmodified Payload]
       ↓
[Trusted Attestation]
```

**Trust anchor**: Public key in `~/.oas-verify/trusted-keys/` or specified via `--trusted-key`

**Key sources** (in order of priority):
1. `--trusted-key <path>` CLI flag
2. `allowed_signers` in signature policy file
3. `~/.oas-verify/trusted-keys/*.pub` directory

#### Establishing Trust

**Initial trust setup**:

1. **Key signing ceremony** (recommended for teams):
   - Generate key pair in secure environment
   - Multiple witnesses verify key fingerprint
   - Document key fingerprint in signed policy

2. **Key distribution via secure channel**:
   - Face-to-face exchange
   - Encrypted email (PGP/GPG)
   - Secure courier (HSM backup)

3. **Public key pinning**:
   ```bash
   # Pin specific key fingerprint in policy
   allowed_signers:
     - identity: "SHA256:d4a5e6f7890123456789012345678901234567890123456789012345678901234"
       public_key: "..."
   ```

#### Revocation

**Key revocation scenarios**:
1. Key compromise (private key leaked)
2. Personnel change (employee leaves)
3. Key expiration (time-based policy)

**Revocation mechanism**:
```yaml
# signature-policy.yaml
version: "0.1.0"
allowed_signers:
  # Remove compromised key from list
  # - identity: "SHA256:compromised-key..."
  #   public_key: "..."

revocation:
  # Revoke signatures older than threshold
  max_signature_age_days: 365

  # Revoke specific fingerprints
  revoked_fingerprints:
    - "SHA256:compromised-key..."
```

**Verification with revocation check**:
```bash
oas-verify verify openapi.yaml \
  --attestation openapi.yaml.sigstore \
  --allowed-signers signature-policy.yaml
# Fails if signer is in revoked_fingerprints
```

### Rekor Integration (Optional, Enterprise)

**What is Rekor?**

Rekor is a transparency log for Sigstore attestations, providing:
- Immutable log of all signatures
- Cryptographic proof of inclusion
- Detection of fraudulent backdated signatures

**Default**: Disabled (requires network, violates offline-first)

**Enable for enterprise**:
```yaml
# signature-policy.yaml (strict tier)
rekor_log_integration:
  enabled: true
  log_server: "https://rekor.sigstore.dev"
  require_inclusion_proof: true
  max_entry_age_seconds: 86400  # 24 hours
```

**Verification flow with Rekor**:
```
1. Verify Ed25519 signature
2. Fetch Rekor entry by signature hash
3. Verify inclusion proof (Merkle tree)
4. Verify entry timestamp (freshness check)
5. Reject if signature not in log or too old
```

**Security properties**:
- **Append-only log**: Cannot rewrite history
- **Merkle tree**: Efficient inclusion proofs
- **Consistency proofs**: Detect log tampering
- **Signed log heads**: Detect forked logs

**Threat model**:
- Rekor compromise → Falls back to local verification
- Log unavailable → Fails open (configurable) or closed
- Backdated signatures → Detected via timestamp comparison

### Audit Logs

#### Hash Chain Integrity

**Structure**: Blockchain-like hash chain

```
Entry 1: prev_hash=000...000, this_hash=sha256(entry1)
Entry 2: prev_hash=sha256(entry1), this_hash=sha256(entry2)
Entry 3: prev_hash=sha256(entry2), this_hash=sha256(entry3)
```

**Tamper detection**:
- Modifying any entry breaks `this_hash`
- Deleting entry breaks `prev_hash` of next entry
- Inserting entry breaks `prev_hash` chain
- Reordering entries breaks hash chain

**Verification**:
```bash
oas-verify audit-log --verify-integrity
# Output: "Hash chain verified: 1,234 entries"
# Or: "Hash chain broken at entry 456 (timestamp: 1736123456)"
```

#### Log Security

**File permissions**:
- Audit log: `0600` (user read/write only) - enforced
- Directory: `0700` (user only) - enforced

**Append-only guarantee**:
- Files opened in append mode (`O_APPEND`)
- No write seek operations
- No file truncation

**Tamper evidence**:
- Any modification breaks hash chain
- Verification detects first broken entry
- Forensic timestamp available

#### Log Injection Protection

**Threat**: Attacker with write access injects fake events

**Mitigations**:
1. **File permissions**: User-only access
2. **Hash chain**: Detects insertion/deletion
3. **Event ID**: UUID v4 (non-guessable)
4. **Timestamp**: Unix epoch (monotonic check possible)
5. **Process tracking**: `hostname` + `pid` fields

**Detection**:
```bash
# Check for gaps in timestamps
oas-verify audit-log --query "timestamp:>1736123400,timestamp:<1736123460"
# Should see continuous events (no gaps > 1s during active validation)
```

#### Sensitive Data in Logs

**Policy**: Redact sensitive information

**Excluded from logs**:
- Request/response examples (may contain API keys)
- Authentication credentials
- PII in spec descriptions

**Included in logs**:
- Email addresses (for accountability)
- File paths (local paths only)
- Git commits (public repos)

**Encryption at rest** (future):
- Support for GPG-encrypted audit logs
- Per-entry encryption with public keys
- Decryption only with private key

### Threat Model

#### Attack Vectors

| Attack | Mitigation | Residual Risk |
|--------|------------|---------------|
| Private key theft | File permissions, encrypted fs | Low (key rotation) |
| Signature forgery | Ed25519 cryptography | Negligible |
| Replay attacks | Timestamp in payload | Low (freshness checks) |
| Spec tampering | Fingerprint in signed payload | Negligible |
| Log injection | Hash chain, file perms | Low (detectable) |
| Log tampering | Hash chain, append-only | Negligible |
| Policy bypass | Policy eval before validation | Low (audit trail) |
| Rekor compromise | Fallback to local verify | Low (transparency) |

#### Assumptions

1. **Cryptographic assumptions**:
   - Ed25519 is secure (no practical attacks known)
   - SHA-256 is preimage-resistant
   - Random number generator is secure

2. **Operational assumptions**:
   - Private keys are stored securely
   - File permissions are enforced by OS
   - Audits are performed regularly

3. **Network assumptions** (when Rekor enabled):
   - TLS protects network traffic
   - Rekor log operator is honest-but-curious
   - Certificate authorities are trusted

#### Denial of Service

**Vectors**:
1. Large spec files → `--max-bytes` limit
2. Deep $ref chains → `--max-ref-depth` limit
3. Many $ref resolutions → `--max-ref-count` limit
4. Large audit logs → Automatic rotation (100MB)
5. Expensive Rego policies → Evaluation timeout (5s)

**Resource limits enforced**:
- Document size: 10 MB (configurable)
- $ref depth: 10 (configurable)
- $ref count: 1000 (configurable)
- Policy evaluation: 5s timeout
- Audit log size: 100MB rotation

### Compliance

#### SOC 2 / ISO 27001

**Audit trails**:
- ✅ All validation events logged
- ✅ Tamper-evident storage (hash chain)
- ✅ User attribution (signer identity)
- ✅ Timestamp tracking (Unix epoch)

**Access control**:
- ✅ RBAC (enterprise tier)
- ✅ Key-based authentication
- ✅ Role-based signing permissions

**Change management**:
- ✅ Attestations provide change provenance
- ✅ Fingerprinting detects drift
- ✅ Policy enforcement prevents unauthorized changes

#### PCI-DSS

**Requirements met**:
- ✅ Audit log retention (1+ years)
- ✅ Immutable log storage (hash chain)
- ✅ Role-based access to signing keys
- � Cryptographic integrity protection

#### FedRAMP

**FIPS 140-2 validation**:
- Ed25519 is not FIPS-validated (use ECDSA/P-256 for FIPS)

**Future support**:
- Add ECDSA/P-256 signing option
- FIPS-validated crypto library integration

## Related Documentation

- [PHASE3.md](docs/PHASE3.md) - Complete Phase 3 guide
- [RFC: Phase 3 Attestations](docs/rfc-phase3-attestations.md) - Signing architecture
- [RFC: Audit Logs](docs/rfc-phase3-audit-logs.md) - Audit log schema
- [RFC.md §10: Security Model](RFC.md#10-security-model) - Normative security requirements
- [TODO.md §6: $ref Resolver + Security Bounds](TODO.md) - Implementation tasks
