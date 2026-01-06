# ADR-001: Runtime Proxy Architecture

**Status:** Proposed
**Date:** 2026-01-06
**Context:** Phase 4 - Runtime Conformance & Drift Detection

## Problem Statement

We need to validate live HTTP traffic against OpenAPI specifications to detect drift between documented APIs and runtime behavior. This requires a proxy that can capture, validate, and report on API conformance in real-time.

## Decision: Explicit Forward Proxy with hyper/tokio

### Chosen Approach

**Build a custom explicit forward proxy using Rust (hyper + tokio)**

### Rationale

| Factor | Decision | Why |
|--------|----------|-----|
| **Control** | Custom build | Full control over validation checkpoints and violation reporting |
| **Integration** | Native | Direct integration with oas-verify validation engine (no IPC/RPC overhead) |
| **Memory safety** | Rust | Same language as oas-verify; no FFI boundary |
| **Performance** | Async I/O | hyper/tokio provides excellent async performance; minimal latency overhead |
| **Maintenance** | Single codebase | One Rust workspace; easier to ship and update |
| **TLS support** | rustls | No OpenSSL dependency; better static binary support |

### Rejected Alternatives

1. **Envoy Proxy with WASM filters**
   - ❌ High complexity; WASM sandbox adds serialization overhead
   - ❌ External dependency (separate binary deployment)
   - ❌ Limited control over violation reporting format

2. **NGINX with Lua scripts**
   - ❌ Dynamic typing (Lua) vs. Rust type safety
   - ❌ IPC overhead for validation calls
   - ❌ Deployment complexity (multiple moving parts)

3. **Transparent reverse proxy**
   - ❌ Requires network routing control (iptables, ARP spoofing)
   - ❌ Harder to deploy (requires network admin privileges)
   - ❌ Client-side TLS issues (certificate installation)

## Deployment Modes

### Mode 1: Explicit Forward Proxy (OSS - Primary)

```
┌─────────┐     HTTP/HTTPS     ┌──────────────┐     HTTP/HTTPS     ┌──────────┐
│ Client  │ ─────────────────> │ oas-proxy    │ ─────────────────> │ Upstream │
│         │ <───────────────── │              │ <───────────────── │ API      │
└─────────┘                     │ (validation) │                   └──────────┘
                                 └──────────────┘
                                        │
                                        ▼
                                 ┌──────────────┐
                                 │ Violation    │
                                 │ Reports      │
                                 └──────────────┘
```

**Configuration:** Client sets `HTTP_PROXY` and `HTTPS_PROXY` environment variables.

**Use cases:**
- Development/staging environments
- CI/CD pipelines
- Local testing
- API gateway integration

**TLS Handling:**
- **HTTP:** Plain text; proxy validates both request and response
- **HTTPS:** Proxy uses `CONNECT` tunnel; terminates TLS at upstream (no MITM)
  - Client validates request headers + method + URL (before CONNECT)
  - Client validates response status + headers (after CONNECT)
  - Body validation NOT possible (encrypted) - documented limitation

### Mode 2: Reverse Proxy (Enterprise - Optional)

```
┌─────────┐     HTTPS (TLS term)    ┌──────────────┐     HTTP/HTTPS    ┌──────────┐
│ Client  │ ──────────────────────> │ oas-proxy    │ ────────────────> │ Upstream │
│         │ <────────────────────── │ (gateway)    │ <──────────────── │ API      │
└─────────┘                         └──────────────┘                  └──────────┘
                                           │
                                           ▼
                                    ┌──────────────┐
                                    │ Analytics    │
                                    │ Dashboard    │
                                    └──────────────┘
```

**Configuration:** DNS points to proxy; proxy acts as API gateway.

**Use cases:**
- Production deployments (with optional TLS termination)
- Sidecar deployment (Kubernetes)
- Enterprise analytics (full request/response visibility)

**TLS Handling:**
- Proxy terminates TLS (has private key)
- Full request/response body validation possible
- Certificate management via Let's Encrypt or provided cert

## Traffic Capture Strategy

### Request Flow

```
1. Client → Proxy: HTTP request
2. Proxy: Extract metadata (method, path, headers, body)
3. Proxy: Match against OpenAPI spec (operationId)
4. Proxy: Validate request (method, params, body schema)
5. Proxy → Upstream: Forward request
6. Proxy ← Upstream: Receive response
7. Proxy: Validate response (status, headers, body schema)
8. Proxy → Client: Forward response
9. Proxy: Log violation if any validation failed
```

### Buffering Strategy

| Payload Type | Strategy | Rationale |
|--------------|----------|-----------|
| Small (<1MB) | Full buffer | Complete validation possible |
| Medium (1-10MB) | Chunked buffer | Validate first N bytes; stream rest |
| Large (>10MB) | Streaming only | Skip body validation; headers only |
| Streaming (chunked) | Passthrough | Validate headers only |

**Configuration:**
```yaml
proxy:
  max_buffer_size: 10MB
  stream_threshold: 1MB
```

## Security Model

### Threat Analysis

| Threat | Impact | Mitigation |
|--------|--------|------------|
| **SSRF** (Server-Side Request Forgery) | Proxy used to attack internal services | Upstream allowlist (default: deny all) |
| **DoS** (large payload attack) | Memory exhaustion | Payload size limits; timeout enforcement |
| **Data exfiltration** (via logs) | Sensitive data in violation reports | Redact sensitive headers/body; sanitization |
| **Credential leakage** | API keys in logs | Header redaction list; secure logging |
| **Proxy abuse** | Open proxy used for attacks | Authentication (enterprise); IP allowlist |

### Security Controls

**OSS Tier:**
```yaml
proxy:
  upstream_allowlist:
    - "https://api.example.com"
    - "http://localhost:3000"
  max_body_size: 10MB
  request_timeout: 30s
  redact_headers:
    - Authorization
    - Cookie
    - X-API-Key
```

**Enterprise Tier:**
```yaml
proxy:
  authentication:
    type: "bearer"  # or "mtls"
  audit_log:
    destination: "https://audit.enterprise.example"
  rate_limit:
    requests_per_second: 1000
```

## Integration with oas-verify

### Shared Components

```
┌─────────────────────────────────────────────────────────┐
│                    oas-verify workspace                  │
├─────────────────────────────────────────────────────────┤
│                                                          │
│  ┌──────────────┐      ┌──────────────┐                │
│  │  oas-proxy   │─────>│   Validation │                │
│  │  (NEW)       │      │   Engine     │                │
│  └──────────────┘      │   (EXISTING) │                │
│                        └──────────────┘                │
│                               │                         │
│                               ▼                         │
│                        ┌──────────────┐                │
│                        │  Rule Engine │                │
│                        │  (EXISTING)  │                │
│                        └──────────────┘                │
│                               │                         │
│                               ▼                         │
│                        ┌──────────────┐                │
│                        │  Report      │                │
│                        │  Generator   │                │
│                        └──────────────┘                │
└─────────────────────────────────────────────────────────┘
```

### Code Structure

```
oas-verify/
├── Cargo.toml
├── src/
│   ├── main.rs              # CLI entry point
│   ├── parse/               # EXISTING: YAML/JSON parsing
│   ├── normalize/           # EXISTING: AST normalization
│   ├── rules/               # EXISTING: Rule engine
│   ├── report/              # EXISTING: Report generation
│   └── proxy/               # NEW: Runtime proxy
│       ├── mod.rs           # Proxy module
│       ├── server.rs        # HTTP server (hyper)
│       ├── upstream.rs      # Upstream connection pool
│       ├── validator.rs     # Real-time validation
│       └── capture.rs       # Traffic capture
└── crates/
    └── oas-proxy/           # NEW: Optional proxy crate
        ├── Cargo.toml
        └── src/
            ├── config.rs    # Proxy configuration
            └── tls.rs       # TLS handling (rustls)
```

## Performance Considerations

### Benchmarks (Target)

| Metric | Target | Rationale |
|--------|--------|-----------|
| Request latency overhead | <5ms p95 | Should not noticeably impact API latency |
| Throughput | >10k RPS | Sufficient for most APIs |
| Memory per connection | <1MB | Support thousands of concurrent connections |
| Cold start | <100ms | Fast CLI startup for testing |

### Optimization Strategies

1. **Async I/O:** tokio provides efficient async request handling
2. **Connection pooling:** Reuse upstream connections (HTTP/2 multiplexing)
3. **Spec caching:** Parse spec once; share across requests
4. **Lazy validation:** Skip validation for known-good paths (allowlist)
5. **Sampling mode:** Validate N% of requests (load shedding)

## OSS vs. Enterprise Feature Boundary

### OSS Features (Always Available)

- Basic HTTP proxy
- Request/response validation
- JSON violation reports
- CLI configuration
- Upstream allowlist
- Header redaction
- Size limits

### Enterprise Features (Licensed)

- Reverse proxy mode
- TLS termination
- Authentication (Bearer, mTLS)
- Audit logging (remote syslog)
- Time-series metrics (InfluxDB/Prometheus)
- Web dashboard
- Auto-remediation suggestions
- Multi-environment tracking
- SLO-based alerting

## Risks and Mitigations

### Technical Risks

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| hyper/tokio insufficient performance | Low | High | Early benchmarking; fallback to Tokio native |
| TLS complexity explodes scope | Medium | High | Start with HTTP only; defer HTTPS CONNECT |
| Spec validation too slow | Low | Medium | Spec pre-compilation; caching |
| Memory leaks from buffering | Medium | Medium | Rigorous load testing; limits enforcement |

### Adoption Risks

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| Users prefer existing proxies (Envoy) | High | Medium | Emphasize integration simplicity |
| Configuration too complex | Medium | High | Sensible defaults; examples |
| HTTPS body validation impossible | High | Low | Document clearly; offer reverse proxy |

## Estimated Effort

### Task Breakdown

| Task | Owner | Effort | Dependencies |
|------|-------|--------|--------------|
| 15A.1 Architecture design (this ADR) | E4 | 1 day | None |
| 15A.2 Create oas-proxy crate | E4 | 2 days | This ADR |
| 15A.3 Basic HTTP proxy | E4 | 3 days | 15A.2 |
| 15A.4 Body buffering | E4 | 2 days | 15A.3 |
| 15A.5 CLI integration | E5 | 2 days | 15A.3 |
| 15A.6 Config file | E5 | 1 day | 15A.5 |
| 15B.1 Operation matching | E5 | 2 days | 15A.3 |
| 15B.2 Request validation | E5 | 2 days | 15B.1 |
| 15B.3 Response validation | E5 | 2 days | 15B.2 |
| 15B.4 Violation reporting | E5 | 2 days | 15B.3 |
| 15B.5 Enforcement mode | E5 | 1 day | 15B.4 |

**Total Phase 4 OSS Core:** ~20 developer-days (~4 weeks with 1 engineer)

## Open Questions

1. **Should we support HTTP/2 upstream?**
   - Recommendation: Start with HTTP/1.1; add HTTP/2 later (hyper supports both)

2. **Should we support WebSocket proxying?**
   - Recommendation: Out of scope for Phase 4; document as passthrough (no validation)

3. **Should violation reports be streaming or batched?**
   - Recommendation: Streaming (write immediately) for OSS; batched (enterprise analytics)

4. **Should we support spec hot-reload?**
   - Recommendation: Yes (SIGHUP or watch file); no restart required

## References

- [hyper](https://hyper.rs/) - Fast and correct HTTP library for Rust
- [tokio](https://tokio.rs/) - Async runtime for Rust
- [rustls](https://docs.rs/rustls/) - TLS library (no OpenSSL dependency)
- [OpenAPI Specification](https://spec.openapis.org/oas/v3.1.0)
- [oas-verify Phase 1-3](./SPEC.md)

## Appendix: Request Flow Diagram

```
┌─────────────────────────────────────────────────────────────────────────┐
│                           REQUEST VALIDATION                            │
└─────────────────────────────────────────────────────────────────────────┘

Client                Proxy                 Upstream
  │                    │                       │
  │ ──── Request ──────>│                       │
  │                    │ Parse spec            │
  │                    │ Match operationId     │
  │                    │ Validate request      │
  │                    │ (VIOLATION?)          │
  │                    │                       │
  │                    │ ──── Forward ─────────>│
  │                    │                       │
  │                    │ <──── Response ────────│
  │                    │                       │
  │                    │ Validate response     │
  │                    │ (VIOLATION?)          │
  │                    │ Log violation         │
  │                    │                       │
  │ <──── Forward ──────│                       │
  │                    │                       │

VIOLATION REPORT:
{
  "operationId": "getUsers",
  "timestamp": "2026-01-06T10:00:00Z",
  "violations": [
    {
      "type": "REQUEST_BODY_SCHEMA",
      "spec_ref": "#/components/schemas/User",
      "message": "Required field 'email' is missing",
      "sample": {"name": "John"}
    }
  ]
}
```

---

**Next Steps:**
1. Review and approve this ADR
2. Create oas-proxy crate (15A.2)
3. Implement basic HTTP proxy (15A.3)
