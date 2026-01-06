# Enterprise CI Workflow Templates

This directory contains GitHub Actions workflow templates for enterprise-grade CI/CD integration with oas-verify.

## Available Workflows

### 1. RBAC Enforcement (`enterprise-rbac.yml`)

Enforces role-based access control policies during validation and signing operations.

**Features:**
- Permission checks before operations
- Role-based validation enforcement
- Audit trail generation
- Compliance reporting

**Usage:**
```yaml
- name: Validate with RBAC
  run: |
    oas-verify verify openapi.yaml \
      --rbac-user "${{ github.actor }}" \
      --rbac-config rbac.json
```

**Roles:**
- `Admin`: Full permissions (sign, validate, verify, configure-policy)
- `Contributor`: Sign and validate
- `Auditor`: Verify and audit only

### 2. Audit Log Archiving (`enterprise-audit-archive.yml`)

Automated archiving and analysis of audit logs.

**Features:**
- Daily scheduled archiving
- Event type segregation
- Statistical analysis
- Integrity verification with checksums
- Configurable retention periods

**Usage:**
```yaml
- name: Archive audit logs
  run: |
    oas-verify audit query \
      --query "after:$(date -d 'yesterday' +%s)" \
      --format json \
      --limit 1000 > audit-export.json
```

**Query Examples:**
```bash
# All failed validations
oas-verify audit query --query "outcome:FAIL"

# Attestations by signer
oas-verify audit query --query "signer:admin@example.com"

# Events by type
oas-verify audit query --query "type:validation"
```

### 3. Policy-as-Code Testing (`enterprise-policy-testing.yml`)

OPA policy validation and compliance testing.

**Features:**
- OPA policy testing with sample data
- Compliance rule validation
- Policy bundle building (WASM)
- Integration testing

**Usage:**
```yaml
- name: Test OPA policy
  run: |
    opa eval -d policies/openapi_policy.rego \
      -i spec.json \
      'data.oas_verify.allow'
```

**Policy Structure:**
```
policies/
├── openapi_policy.rego    # Main policy rules
├── test/                  # Test data
│   ├── valid_spec.json
│   └── invalid_*.json
└── bundle/               # Policy bundle for deployment
```

## Integration Guide

### Step 1: Copy workflows to your repository

```bash
cp .github/workflows/enterprise-*.yml your-repo/.github/workflows/
```

### Step 2: Configure RBAC

Create `rbac.json`:
```json
{
  "users": [
    {
      "id": "user-id",
      "email": "user@example.com",
      "role": "Admin"
    }
  ]
}
```

### Step 3: Create OPA policies

Create `policies/openapi_policy.rego`:
```rego
package oas_verify

default allow := false

allow if {
    count(violations) == 0
}

violations[msg] if {
    # Your policy rules here
}
```

### Step 4: Enable audit logging

Audit logs are automatically enabled. Query them:
```bash
oas-verify audit query --format text
```

## Permissions Required

```yaml
permissions:
  contents: read
  actions: write      # For artifact uploads
  pull-requests: write  # For PR comments
```

## Artifacts Generated

| Workflow | Artifacts | Retention |
|----------|-----------|-----------|
| RBAC | rbac-compliance-report | 90 days |
| Audit | audit-archive-*, audit-integrity-* | 90 days |
| Policy | opa-policy-test-report, policy-compliance-report, opa-policy-bundle | 90 days |

## Customization

### Custom Retention

```yaml
- name: Upload archive
  uses: actions/upload-artifact@v4
  with:
    retention-days: 180  # Custom retention
```

### Custom Schedule

```yaml
on:
  schedule:
    - cron: '0 0 * * 0'  # Weekly instead of daily
```

### Custom Policy Directory

```yaml
- name: Test with custom policies
  run: |
    oas-verify verify spec.yaml --policy-dir custom-policies/
```

## Troubleshooting

### RBAC Check Fails

Ensure the user is defined in `rbac.json` with appropriate role.

### Policy Evaluation Fails

Check OPA policy syntax:
```bash
opa fmt policies/*.rego
opa check policies/*.rego
```

### Audit Log Not Found

Ensure audit logging is enabled in `oas-verify` config:
```bash
oas-verify verify spec.yaml --audit-log /var/log/oas-verify/audit.jsonl
```

## Security Considerations

1. **RBAC Config**: Store `rbac.json` in secrets, not repo
2. **Audit Logs**: Archive regularly and enforce retention
3. **Policy Secrets**: Never commit secrets in OPA policies
4. **Artifact Access**: Restrict artifact download permissions

## Example: Full Enterprise Pipeline

```yaml
name: Enterprise API Validation

on:
  pull_request:
    branches: [main]

jobs:
  validate:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install oas-verify
        run: cargo install --path oas-verify

      - name: Check RBAC permissions
        run: |
          oas-verify rbac check \
            --user "${{ github.actor }}" \
            --permission sign

      - name: Validate with policy
        run: |
          oas-verify verify openapi.yaml \
            --policy-dir policies/ \
            --rbac-user "${{ github.actor }}"

      - name: Sign if valid
        if: success()
        run: |
          oas-verify attest sign openapi.yaml \
            --rbac-user "${{ github.actor }}"

      - name: Query audit log
        run: |
          oas-verify audit query \
            --query "type:validation" \
            --format json > audit.json
```

## Additional Resources

- [OPA Documentation](https://www.openpolicyagent.org/docs/latest/)
- [RBAC Configuration](../rbac.md)
- [Audit Log Query](../audit-query.md)
- [Policy Development](../policy-development.md)
