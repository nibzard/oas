# Runtime Validation Deployment Examples

This directory contains practical deployment examples for the oas-verify runtime validation proxy, including Docker Compose, Kubernetes manifests, and CI/CD workflows.

## Quick Start

### Option 1: Docker Compose (Local Development)

The fastest way to try runtime validation locally:

```bash
# Start the proxy with mock API
docker-compose up -d

# Check the proxy is running
docker-compose logs oas-verify-proxy

# Generate some test traffic
docker-compose --profile load-test up traffic-generator

# View the proxy reports
docker-compose --profile reports up report-viewer
open http://localhost:8081
```

**Stop everything:**
```bash
docker-compose down
```

### Option 2: Kubernetes (Production)

Deploy to a Kubernetes cluster:

```bash
# Apply the OpenAPI spec ConfigMap
kubectl apply -f k8s/configmap.yaml

# Deploy the proxy
kubectl apply -f k8s/deployment.yaml

# Check the pods
kubectl get pods -l app=oas-verify-proxy

# Port-forward to test locally
kubectl port-forward svc/oas-verify-proxy 8080:80

# Test the proxy
curl http://localhost:8080/users
```

**View logs:**
```bash
kubectl logs -l app=oas-verify-proxy --tail=100 -f
```

**Scale up:**
```bash
kubectl scale deployment oas-verify-proxy --replicas=5
```

### Option 3: CI/CD (GitHub Actions)

Copy the workflow to your repository:

```bash
cp .github/workflows/runtime-validation.yml .github/workflows/
git add .github/workflows/runtime-validation.yml
git commit -m "Add runtime validation CI/CD workflow"
git push
```

The workflow will:
1. Validate your OpenAPI spec
2. Test runtime proxy with mock API
3. Detect schema drift
4. Generate coverage reports
5. Run regression tests

---

## Architecture

```
┌──────────────┐
│   Client     │
└──────┬───────┘
       │
       ↓
┌─────────────────────────────┐
│   oas-verify-proxy         │
│   (Runtime Validation)      │
│   - Validates requests      │
│   - Tracks coverage         │
│   - Detects drift           │
│   - Reports violations      │
└──────┬──────────────────────┘
       │
       ↓
┌──────────────┐
│  Mock API    │
│  (Test API)  │
└──────────────┘
```

---

## Configuration

### Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `OAS_VERIFY_SPEC` | Path to OpenAPI spec | Required |
| `OAS_VERIFY_LISTEN` | Listen address | `0.0.0.0:8080` |
| `OAS_VERIFY_UPSTREAM` | Upstream API URL | Required |
| `OAS_VERIFY_LOG_LEVEL` | Log level | `info` |
| `OAS_VERIFY_ENFORCE` | Block invalid requests | `false` |

### Example: Override environment variables

**Docker Compose:**
```yaml
services:
  oas-verify-proxy:
    environment:
      - OAS_VERIFY_ENFORCE=true
      - OAS_VERIFY_LOG_LEVEL=debug
```

**Kubernetes:**
```yaml
env:
  - name: OAS_VERIFY_ENFORCE
    value: "true"
  - name: OAS_VERIFY_LOG_LEVEL
    value: "debug"
```

---

## Deployment Modes

### Forward Proxy

**Use case:** Development/testing environments

The proxy sits between your HTTP client and the API:

```bash
export HTTP_PROXY=http://localhost:8080
curl http://api.example.com/users
```

### Reverse Proxy

**Use case:** Production environments

Clients connect to the proxy, which forwards to the API:

```bash
curl http://proxy.example.com/users
```

### Traffic Mirroring

**Use case:** Shadow testing

The proxy validates traffic without forwarding it:

```bash
oas-verify proxy --mirror-mode --spec openapi.yaml
```

---

## What Gets Validated

1. **Undefined Operations** - Calls to paths/methods not in the spec
2. **Schema Drift** - Response fields that don't match the schema
3. **Deprecated Usage** - Use of deprecated fields/operations
4. **Status Codes** - Response codes not defined in the spec

---

## Reports

### Coverage Report

Shows which operations are defined vs actually called:

```json
{
  "total_ops": 10,
  "covered_ops": 7,
  "coverage_percent": 70,
  "undefined_operations": [
    {
      "method": "GET",
      "path": "/admin",
      "call_count": 42
    }
  ]
}
```

### Drift Report

Shows schema mismatches between spec and actual API:

```json
{
  "operations_drift": [
    {
      "operation_id": "getUserById",
      "drift_detected": true,
      "type_mismatches": [
        {
          "field_path": "id",
          "expected_type": "integer",
          "actual_type": "string"
        }
      ]
    }
  ]
}
```

### Validation Report

Shows all validation violations detected:

```json
{
  "violations": [
    {
      "rule_id": "OAS31.RUNTIME.UNDEFINED_OPERATION",
      "operation": "GET /admin",
      "count": 42
    }
  ]
}
```

---

## Testing

### Run the test suite

```bash
# Unit tests
cd ../../oas-verify
cargo test --test proxy_regression

# Integration tests
cd ../../oas-torture-suite/harness/rt-validate
cargo test

# All runtime tests
cd ../../oas-torture-suite
make test-runtime
```

---

## Troubleshooting

### Proxy won't start

**Error:** `Failed to bind to 127.0.0.1:8080`

**Solution:** Port already in use. Either stop the conflicting service or use a different port:

```bash
export OAS_VERIFY_LISTEN=127.0.0.1:8081
docker-compose up
```

### "No validator configured"

**Error:** `Coverage report failed: No validator configured`

**Solution:** Ensure the OpenAPI spec is mounted correctly:

```bash
docker-compose config | grep -A 5 volumes:
```

### Spec validation errors

**Error:** `Failed to parse OpenAPI spec: invalid reference`

**Solution:** Validate the spec first:

```bash
oas-verify verify spec/openapi.yaml
```

---

## Next Steps

1. **Customize the spec** - Edit `spec/openapi.yaml` to match your API
2. **Configure deployment** - Adjust environment variables for your needs
3. **Set up monitoring** - Integrate reports with your observability platform
4. **Add to CI/CD** - Copy the GitHub Actions workflow to your repository

---

## Related Documentation

- [PHASE4.md](../../docs/PHASE4.md) - Full Phase 4 documentation
- [ADR-001](../../docs/ADR-001-proxy-architecture.md) - Architecture decisions
- [README](../../README.md) - Main project README

---

## License

Apache-2.0

## Support

- Open an issue on [GitHub](https://github.com/oas-dev/oas-verify/issues)
- Check the [documentation](../../docs/)
- Join the community discussions
