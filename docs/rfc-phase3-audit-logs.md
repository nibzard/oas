# RFC: Phase 3 Enterprise - Audit Log Schema

**Version:** 0.1
**Date:** 2026-01-06
**Status:** Proposed
**Related Tasks:** 760, 763-769

## Abstract

This RFC specifies the audit log schema for oas-verify Phase 3 enterprise features, enabling tamper-evident tracking of validation events, attestation chains, and policy decisions. The design supports append-only log storage with cryptographic integrity verification, enabling compliance audits and forensic analysis.

## 1. Motivation

### 1.1 Why Audit Logs Matter

Enterprise API governance requires:
- **Compliance**: SOC 2, ISO 27001, PCI-DSS audit trails
- **Forensics**: Who validated what, when, and with what result?
- **Accountability**: Link validation events to human identities
- **Provenance**: Track attestation chains from signing to deployment
- **Policy governance**: Which policies were applied and why?

### 1.2 Project Alignment

- **Deterministic**: Same event produces identical log entry
- **Offline-first**: Local file-based storage (no database required)
- **Append-only**: Logs are immutable once written
- **Cryptographic**: Hash chain for tamper detection
- **Queryable**: CLI and programmatic interfaces for log search

### 1.3 Use Cases

1. **Regulatory audit**: "Show all validation events for production APIs in Q4 2025"
2. **Incident response**: "Which specs changed before the outage?"
3. **Policy compliance**: "Are unsigned specs being deployed to prod?"
4. **Performance analysis**: "What's the validation failure rate by team?"
5. **Attestation tracking**: "Who signed this spec and was the policy satisfied?"

## 2. Design Decisions

### 2.1 Storage Format: JSON Lines (JSONL)

**Decision**: Use JSON Lines format (newline-delimited JSON)

**Rationale:**
- **Append-only**: Easy to write atomically (line-by-line)
- **Human-readable**: Can view with `cat` or text editors
- **Tool-friendly**: Parse with `jq`, standard JSON libraries
- **Streamable**: Process logs without loading entire file
- **Compressible**: Standard gzip for archival

**Format:**
```jsonl
{"event_id": "...", "timestamp": 1736123456, "type": "validation", ...}
{"event_id": "...", "timestamp": 1736123467, "type": "validation", ...}
```

### 2.2 Storage Location

**Default:** `~/.oas-verify/audit.log`

**Configurable:** `--audit-log <path>`

**Rotation:**
- Automatic rotation at 100MB
- Retains last 10 files by default
- Compression with `gzip` after rotation

### 2.3 Integrity: Hash Chain

**Decision**: Each entry includes hash of previous entry (blockchain-like)

**Rationale:**
- **Tamper-evident**: Detect modifications to historical entries
- **Efficient**: No separate index or signature required
- **Verifiable**: Re-compute hash chain to detect tampering

**Structure:**
```json
{
  "event_id": "evt_1a2b3c4d",
  "timestamp": 1736123456,
  "type": "validation",
  "prev_hash": "sha256:abc123...",
  "this_hash": "sha256:def456...",
  ...
}
```

## 3. Event Schema

### 3.1 Common Fields (All Events)

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `event_id` | string | Yes | Unique event identifier (UUID v4) |
| `timestamp` | integer | Yes | Unix epoch seconds (UTC) |
| `type` | enum | Yes | Event type: `validation`, `attestation_creation`, `attestation_verification`, `policy_evaluation` |
| `prev_hash` | string | Yes | SHA-256 of previous entry (hex) |
| `this_hash` | string | Yes | SHA-256 of this entry (hex) |
| `version` | string | Yes | Audit log schema version (semver) |
| `hostname` | string | No | Hostname where event occurred |
| `pid` | integer | No | Process ID |
| `cli_version` | string | Yes | oas-verify version |
| `command` | string | Yes | CLI command executed |
| `argv` | array | Yes | Full command-line arguments |
| `cwd` | string | Yes | Current working directory |
| `git_commit` | string | No | Git commit SHA (if in git repo) |
| `git_branch` | string | No | Git branch name (if in git repo) |

### 3.2 Validation Event

**Type:** `validation`

Emitted when `oas-verify verify` is executed.

```json
{
  "event_id": "evt_1a2b3c4d5e6f7g8h",
  "timestamp": 1736123456,
  "type": "validation",
  "prev_hash": "sha256:0000000000000000000000000000000000000000000000000000000000000000",
  "this_hash": "sha256:abc123...",
  "version": "0.1.0",
  "cli_version": "0.1.0",
  "command": "verify",
  "argv": ["verify", "openapi.yaml", "--policy", "production.yaml"],
  "cwd": "/home/user/api-specs",
  "git_commit": "a1b2c3d4e5f6...",
  "git_branch": "main",
  "spec": {
    "path": "openapi.yaml",
    "fingerprint": {
      "sha256": "def456...",
      "surface_sha256": "789abc...",
      "byte_length": 12345
    },
    "oas_version": "3.1",
    "title": "My API",
    "version": "1.0.0"
  },
  "validation": {
    "outcome": "PASS",
    "duration_ms": 45,
    "summary": {
      "total": 5,
      "error": 0,
      "warn": 2,
      "info": 3
    },
    "rules_checked": 58,
    "rules_passed": 56,
    "rules_failed": 0,
    "rules_skipped": 2
  },
  "policy": {
    "enabled": true,
    "policy_file": "production.yaml",
    "rules_allowed": 10,
    "rules_blocked": 48
  },
  "attestation": {
    "present": true,
    "path": "openapi.yaml.sigstore",
    "verified": true,
    "signer_email": "alice@example.com",
    "signature_keyid": "SHA256:123...",
    "timestamp": 1736123400
  },
  "opa_policy": {
    "enabled": true,
    "policy_dir": "./policies",
    "entry_rule": "data.oas_verify.allow",
    "decision": "allow",
    "reason": "Policy satisfied",
    "eval_duration_ms": 8,
    "violations": []
  }
}
```

### 3.3 Attestation Creation Event

**Type:** `attestation_creation`

Emitted when `oas-verify verify --sign` creates a signature.

```json
{
  "event_id": "evt_2b3c4d5e6f7g8h9i",
  "timestamp": 1736123467,
  "type": "attestation_creation",
  "prev_hash": "sha256:abc123...",
  "this_hash": "sha256:def456...",
  "version": "0.1.0",
  "cli_version": "0.1.0",
  "command": "verify",
  "argv": ["verify", "openapi.yaml", "--sign"],
  "cwd": "/home/user/api-specs",
  "spec": {
    "path": "openapi.yaml",
    "fingerprint": {
      "sha256": "abc123..."
    },
    "oas_version": "3.1"
  },
  "validation": {
    "outcome": "PASS",
    "duration_ms": 45
  },
  "attestation": {
    "output_path": "openapi.yaml.sigstore",
    "key_fingerprint": "SHA256:789...",
    "algorithm": "Ed25519",
    "payload_size_bytes": 1234
  },
  "signer": {
    "key_path": "/home/user/.oas-verify/signing-key.pem"
  }
}
```

### 3.4 Attestation Verification Event

**Type:** `attestation_verification`

Emitted when `oas-verify verify-attestation` is executed.

```json
{
  "event_id": "evt_3c4d5e6f7g8h9i0j",
  "timestamp": 1736123480,
  "type": "attestation_verification",
  "prev_hash": "sha256:def456...",
  "this_hash": "sha256:789abc...",
  "version": "0.1.0",
  "cli_version": "0.1.0",
  "command": "verify-attestation",
  "argv": ["verify-attestation", "openapi.yaml.sigstore"],
  "cwd": "/home/user/api-specs",
  "attestation": {
    "path": "openapi.yaml.sigstore",
    "verified": true,
    "signer_email": "alice@example.com",
    "signature_keyid": "SHA256:123...",
    "payload_fingerprint": "sha256:abc123...",
    "signing_timestamp": 1736123400,
    "verification_timestamp": 1736123480
  },
  "policy": {
    "allowed_signers": ["alice@example.com", "bob@example.com"],
    "key_required": true,
    "signature_valid": true,
    "signer_allowed": true
  }
}
```

### 3.5 Policy Evaluation Event (OPA)

**Type:** `policy_evaluation`

Emitted when OPA policy is evaluated (separate from validation event for clarity).

```json
{
  "event_id": "evt_4d5e6f7g8h9i0j1k",
  "timestamp": 1736123500,
  "type": "policy_evaluation",
  "prev_hash": "sha256:789abc...",
  "this_hash": "sha256:def012...",
  "version": "0.1.0",
  "cli_version": "0.1.0",
  "command": "verify",
  "argv": ["verify", "openapi.yaml", "--opa-policy", "./policies"],
  "cwd": "/home/user/api-specs",
  "spec": {
    "path": "openapi.yaml",
    "fingerprint": {
      "sha256": "abc123..."
    }
  },
  "policy_engine": {
    "type": "opa",
    "version": "0.60.0",
    "policy_dir": "./policies",
    "entry_rule": "data.oas_verify.allow"
  },
  "policy_input": {
    "spec": {
      "fingerprint": "sha256:abc123...",
      "oas_version": "3.1",
      "has_security": true
    },
    "validation": {
      "outcome": "PASS",
      "error_count": 0
    },
    "environment": {
      "git_branch": "main",
      "ci": true,
      "tier": "production"
    }
  },
  "policy_decision": {
    "result": "allow",
    "reason": "Policy satisfied: signed by approved signer",
    "eval_duration_ms": 8,
    "violations": []
  }
}
```

## 4. JSON Schema

**File:** `docs/audit-log-schema.json`

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://oas-verify.org/schemas/audit-log-v0.1.0.json",
  "title": "OAS Verify Audit Log Entry",
  "description": "Schema for audit log entries in oas-verify Phase 3",
  "type": "object",
  "required": ["event_id", "timestamp", "type", "prev_hash", "this_hash", "version", "cli_version", "command", "argv", "cwd"],
  "properties": {
    "event_id": {
      "type": "string",
      "pattern": "^evt_[a-z0-9]{16,32}$",
      "description": "Unique event identifier"
    },
    "timestamp": {
      "type": "integer",
      "minimum": 0,
      "description": "Unix epoch seconds"
    },
    "type": {
      "type": "string",
      "enum": ["validation", "attestation_creation", "attestation_verification", "policy_evaluation"],
      "description": "Event type"
    },
    "prev_hash": {
      "type": "string",
      "pattern": "^sha256:[a-f0-9]{64}$",
      "description": "SHA-256 hash of previous entry"
    },
    "this_hash": {
      "type": "string",
      "pattern": "^sha256:[a-f0-9]{64}$",
      "description": "SHA-256 hash of this entry"
    },
    "version": {
      "type": "string",
      "pattern": "^\\d+\\.\\d+\\.\\d+$",
      "description": "Audit log schema version"
    },
    "hostname": {
      "type": "string",
      "description": "Hostname where event occurred"
    },
    "pid": {
      "type": "integer",
      "minimum": 1,
      "description": "Process ID"
    },
    "cli_version": {
      "type": "string",
      "description": "oas-verify version"
    },
    "command": {
      "type": "string",
      "description": "CLI command executed"
    },
    "argv": {
      "type": "array",
      "items": {"type": "string"},
      "description": "Command-line arguments"
    },
    "cwd": {
      "type": "string",
      "description": "Current working directory"
    },
    "git_commit": {
      "type": "string",
      "pattern": "^[a-f0-9]{7,40}$",
      "description": "Git commit SHA"
    },
    "git_branch": {
      "type": "string",
      "description": "Git branch name"
    },
    "spec": {
      "$ref": "#/$defs/spec_info"
    },
    "validation": {
      "$ref": "#/$defs/validation_info"
    },
    "attestation": {
      "$ref": "#/$defs/attestation_info"
    },
    "policy": {
      "$ref": "#/$defs/policy_info"
    },
    "opa_policy": {
      "$ref": "#/$defs/opa_policy_info"
    },
    "policy_engine": {
      "$ref": "#/$defs/policy_engine_info"
    },
    "policy_input": {
      "$ref": "#/$defs/policy_input_info"
    },
    "policy_decision": {
      "$ref": "#/$defs/policy_decision_info"
    }
  },
  "$defs": {
    "spec_info": {
      "type": "object",
      "properties": {
        "path": {"type": "string"},
        "fingerprint": {
          "type": "object",
          "properties": {
            "sha256": {"type": "string", "pattern": "^[a-f0-9]{64}$"},
            "surface_sha256": {"type": "string", "pattern": "^[a-f0-9]{64}$"},
            "byte_length": {"type": "integer", "minimum": 0}
          }
        },
        "oas_version": {"type": "string", "enum": ["3.0", "3.1", "3.2"]},
        "title": {"type": "string"},
        "version": {"type": "string"}
      }
    },
    "validation_info": {
      "type": "object",
      "properties": {
        "outcome": {"type": "string", "enum": ["PASS", "FAIL"]},
        "duration_ms": {"type": "integer", "minimum": 0},
        "summary": {
          "type": "object",
          "properties": {
            "total": {"type": "integer", "minimum": 0},
            "error": {"type": "integer", "minimum": 0},
            "warn": {"type": "integer", "minimum": 0},
            "info": {"type": "integer", "minimum": 0}
          }
        },
        "rules_checked": {"type": "integer", "minimum": 0},
        "rules_passed": {"type": "integer", "minimum": 0},
        "rules_failed": {"type": "integer", "minimum": 0},
        "rules_skipped": {"type": "integer", "minimum": 0}
      }
    },
    "attestation_info": {
      "type": "object",
      "properties": {
        "present": {"type": "boolean"},
        "path": {"type": "string"},
        "verified": {"type": "boolean"},
        "signer_email": {"type": "string", "format": "email"},
        "signature_keyid": {"type": "string"},
        "timestamp": {"type": "integer", "minimum": 0}
      }
    },
    "policy_info": {
      "type": "object",
      "properties": {
        "enabled": {"type": "boolean"},
        "policy_file": {"type": "string"},
        "rules_allowed": {"type": "integer", "minimum": 0},
        "rules_blocked": {"type": "integer", "minimum": 0}
      }
    },
    "opa_policy_info": {
      "type": "object",
      "properties": {
        "enabled": {"type": "boolean"},
        "policy_dir": {"type": "string"},
        "entry_rule": {"type": "string"},
        "decision": {"type": "string", "enum": ["allow", "deny"]},
        "reason": {"type": "string"},
        "eval_duration_ms": {"type": "integer", "minimum": 0},
        "violations": {
          "type": "array",
          "items": {"type": "object"}
        }
      }
    }
  }
}
```

## 5. CLI Interface

### 5.1 Enable Audit Logging

```bash
# Enable audit logging to default location
oas-verify verify openapi.yaml --audit-log

# Specify custom log path
oas-verify verify openapi.yaml --audit-log /var/log/oas-verify/audit.log
```

### 5.2 Query Audit Logs

```bash
# Query recent events
oas-verify audit-log --query "timestamp:>1736123400"

# Query by spec fingerprint
oas-verify audit-log --query "spec.fingerprint:sha256:abc123..."

# Query by signer
oas-verify audit-log --query "attestation.signer_email:alice@example.com"

# Query failed validations
oas-verify audit-log --query "validation.outcome:FAIL"

# Query policy decisions
oas-verify audit-log --query "opa_policy.decision:deny"

# Time range query
oas-verify audit-log --query "timestamp:>=1736123400,timestamp:<1736124000"

# Count events by type
oas-verify audit-log --summary --group-by type
```

### 5.3 Verify Log Integrity

```bash
# Verify hash chain (detect tampering)
oas-verify audit-log --verify-integrity

# Output: "Hash chain verified: 1,234 entries from 2025-01-01 to 2026-01-06"
# Or: "Hash chain broken at entry 456 (timestamp: 1736123456)"
```

### 5.4 Export and Archive

```bash
# Export to JSON array
oas-verify audit-log --export audit-export.json

# Export time range
oas-verify audit-log --export q4-2025.json --query "timestamp:>=1735689600,timestamp:<1738368000"

# Compress old logs
oas-verify audit-log --rotate --compress
```

## 6. Implementation Tasks

### 6.1 Phase 3 Enterprise: Audit Log Core (E5)

- [ ] Implement `audit/` module
  - [ ] `Event` struct and event-type variants
  - [ ] `EventWriter` for append-only file writing
  - [ ] Hash chain generation and verification
  - [ ] File rotation at size limit
  - [ ] Compression of rotated files
- [ ] Add `--audit-log <path>` CLI flag
- [ ] Generate and emit validation events
- [ ] Generate and emit attestation events
- [ ] Unit tests for hash chain verification

### 6.2 Phase 3 Enterprise: Audit Log Query (E6)

- [ ] Implement `EventReader` for log parsing
- [ ] Implement query parser (field:operator:value syntax)
- [ ] Add `audit-log` subcommand
- [ ] Implement `--query` flag with filters
- [ ] Implement `--summary` flag for aggregation
- [ ] Implement `--export` flag for JSON export
- [ ] Integration tests for query accuracy

### 6.3 Phase 3 Enterprise: Log Integration

- [ ] Integrate audit logging into validation pipeline
- [ ] Integrate audit logging into attestation creation
- [ ] Integrate audit logging into attestation verification
- [ ] Integrate audit logging into OPA policy evaluation
- [ ] Ensure all error paths emit events

### 6.4 Phase 3 Enterprise: Integrity Verification

- [ ] Implement `--verify-integrity` flag
- [ ] Re-compute hash chain
- [ ] Detect and report tampering
- [ ] Provide forensic details on first broken entry

## 7. Integration with OPA Policies

**Audit logs become queryable in OPA policies:**

```rego
package oas_verify

# Block if more than 5 failed validations in last hour
allow {
    count(failed_validations_last_hour) < 5
}

failed_validations_last_hour[result] {
    some event
    input.audit_log[event]
    event.type == "validation"
    event.validation.outcome == "FAIL"
    event.timestamp > input.current_timestamp - 3600
    result := event.spec.fingerprint
}
```

This requires loading audit log entries as input to OPA (future enhancement).

## 8. Security Considerations

### 8.1 Log Injection

**Threat:** Attacker with write access to log file could inject fake events

**Mitigations:**
- File permissions: `0600` (user read/write only)
- Directory permissions: `0700` (user only)
- Hash chain: Detects insertion/deletion
- Event ID: UUID v4 (non-guessable)

### 8.2 Log Tampering

**Threat:** Attacker modifies past events to hide malicious activity

**Mitigations:**
- Hash chain: Any modification breaks chain
- Read-only mode: Support marking logs as immutable
- Append-only: File opened in append mode only
- Backup logs: Copy to read-only storage

### 8.3 Sensitive Data Leakage

**Threat:** Logs contain sensitive API details

**Mitigations:**
- Redact examples from validation output
- Exclude request/response bodies
- Document what is logged
- Support encryption at rest (future)

### 8.4 Denial of Service

**Threat:** Attacker fills disk with audit events

**Mitigations:**
- Automatic rotation at size limit
- Max rotation count (default: 10)
- Rate limiting (max events per second)
- Disk space checks before write

## 9. Performance Considerations

| Metric | Target | Notes |
|--------|--------|-------|
| Write latency | <5ms | Per event (append-only, no fsync) |
| Hash computation | <1ms | SHA-256 of entry (~1KB) |
| File size | ~1KB/event | Typical validation event |
| Rotation threshold | 100MB | ~100K events |
| Query performance | <100ms | Full log scan (unindexed) |
| Export performance | <1s | 10K events |

## 10. Alternatives Considered

### 10.1 SQLite Database (Rejected)

**Pros:**
- Efficient querying with indexes
- ACID transactions
- Compact storage

**Cons:**
- Requires database library
- Not human-readable
- Not streaming-friendly
- More complex implementation

**Decision:** Rejected. JSONL is simpler, sufficient for current needs.

### 10.2 Syslog / Journalctl (Rejected)

**Pros:**
- Standard system logging
- Built-in rotation/compression
- Integration with log aggregation

**Cons:**
- Requires system configuration
- Not portable across platforms
- Lossy (some fields dropped)
- Harder to query with custom filters

**Decision:** Rejected. Application-specific logs are more flexible.

### 10.3 Remote Logging Service (Rejected)

**Pros:**
- Centralized log management
- No local storage concerns

**Cons:**
- Requires network (violates offline-first)
- External dependency
- Not OSS-friendly

**Decision:** Rejected. Could be added as enterprise feature later.

## 11. Future Enhancements

### 11.1 Indexed Queries

- Build SQLite index for fast queries
- Background index rebuild on rotation
- `--index` flag to enable

### 11.2 Log Aggregation

- Merge logs from multiple hosts
- Detect spec validation across fleet
- Generate compliance reports

### 11.3 RBAC Integration

- Add `actor` field (user identity)
- Track who ran validation (not just hostname)
- Support for identity providers (OIDC)

### 11.4 Encryption at Rest

- Encrypt audit logs with public key
- Decrypt with private key for queries
- Support for key rotation

## 12. Open Questions

1. **Log retention**: What is default retention period?
   - **Recommendation**: 90 days (configurable)

2. **Consent**: Should audit logging be opt-in or opt-out?
   - **Recommendation**: Opt-in via `--audit-log` flag

3. **PII handling**: How to handle email addresses in logs?
   - **Recommendation**: Log as-is (required for accountability)

4. **Log rotation**: Should old logs be deleted or archived?
   - **Recommendation**: Delete by default, archive flag available

## 13. Acceptance Criteria

Task 760 is complete when:
1. ✅ Audit log schema defined
2. ✅ Event types specified (validation, attestation, policy)
3. ✅ Common fields documented
4. ✅ Hash chain integrity mechanism designed
5. ✅ Storage format decision justified
6. ✅ CLI interface specified
7. ✅ Security considerations documented
8. ✅ Implementation tasks identified

## 14. References

- [JSON Lines](https://jsonlines.org/)
- [Audit Data Specification (NIST)](https://csrc.nist.gov/projects/audit-data-specification)
- [OCM Audit Log Format (Open Policy Agent)](https://www.openpolicyagent.org/docs/latest/audit/)
- [CloudAudit (OAuth 2.0)](https://cloud.google.com/logging/docs/audit
