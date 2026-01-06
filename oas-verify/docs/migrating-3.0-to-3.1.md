# Migrating from OpenAPI 3.0 to 3.1

This guide helps you migrate your OpenAPI 3.0.x specifications to OpenAPI 3.1.0, leveraging the full power of JSON Schema Draft 2020-12 and improved specification clarity.

## Table of Contents

- [Why Migrate?](#why-migrate)
- [Key Differences Overview](#key-differences-overview)
- [Migration Workflow](#migration-workflow)
- [Breaking Changes](#breaking-changes)
- [Step-by-Step Migration](#step-by-step-migration)
- [Migration Checklist](#migration-checklist)
- [Common Pitfalls](#common-pitfalls)
- [Tools and Automation](#tools-and-automation)

---

## Why Migrate?

OpenAPI 3.1 brings several advantages:

1. **Full JSON Schema Draft 2020-12 Support**: Use modern JSON Schema features like `dependentSchemas`, `prefixItems`, `unevaluatedProperties`
2. **Better $ref Behavior**: Reference objects can have `summary` and `description` siblings for documentation
3. **Schema Objects Are True JSON Schemas**: No more hybrid schema dialect confusion
4. **Webhooks Support**: Define inbound webhook operations alongside your API
5. **Improved Clarity**: Many ambiguities in 3.0.x are resolved in 3.1.0

---

## Key Differences Overview

| Feature | OpenAPI 3.0.x | OpenAPI 3.1.0 |
|---------|--------------|---------------|
| **Version Field** | `openapi: "3.0.x"` | `openapi: "3.1.0"` |
| **JSON Schema** | Draft 2019-09 subset | Full Draft 2020-12 |
| **$ref Siblings** | MUST NOT have siblings | MAY have `summary`, `description` |
| **Webhooks** | Not supported | Supported at root level |
| **Schema $schema** | Not specified | Recommended: `https://json-schema.org/draft/2020-12/schema` |
| **Path Item $ref** | Reference Object | Reference Object with relaxed sibling rules |

---

## Migration Workflow

### Quick Start

```bash
# 1. Validate your OAS 3.0 spec
oas-verify verify openapi.yaml -o 3.0

# 2. Create a backup
cp openapi.yaml openapi-3.0-backup.yaml

# 3. Make migration changes (see below)

# 4. Validate as OAS 3.1
oas-verify verify openapi.yaml -o 3.1

# 5. Compare before/after
oas-verify diff openapi-3.0-backup.yaml openapi.yaml
```

---

## Breaking Changes

### 1. Version Field Update

**OAS 3.0:**
```yaml
openapi: 3.0.3
```

**OAS 3.1:**
```yaml
openapi: 3.1.0
```

This is the single required change. However, additional changes may be needed depending on your spec's complexity.

---

### 2. $ref Sibling Rules

**OAS 3.0:** Reference Objects MUST NOT have sibling properties (except in specific cases).

**OAS 3.1:** Reference Objects MAY have `summary` and `description` siblings. Other siblings are still ignored but this is now explicitly documented.

**Migration Action:** No change required if you followed 3.0 best practices. If you have siblings besides `$ref`, consider:
- Moving documentation to `summary`/`description`
- Or converting to inline schema

**OAS 3.0 (invalid in 3.1 if other siblings present):**
```yaml
components:
  schemas:
    User:
      type: object
      properties:
        address:
          $ref: '#/components/schemas/Address'
          description: User address  # INVALID in 3.0, tolerated in 3.1
```

**OAS 3.1 (explicitly allowed):**
```yaml
components:
  schemas:
    User:
      type: object
      properties:
        address:
          $ref: '#/components/schemas/Address'
          description: User address  # VALID in 3.1
```

---

### 3. JSON Schema Alignment

**OAS 3.0:** Schema Object uses subset of JSON Schema Draft 2019-09 with OAS-specific additions.

**OAS 3.1:** Schema Object uses full JSON Schema Draft 2020-12.

**Migration Actions:**

1. **Add `$schema` (recommended):**
   ```yaml
   components:
     schemas:
       User:
       $schema: https://json-schema.org/draft/2020-12/schema
       type: object
   ```

2. **Review deprecated keywords:**
   - No major deprecations between Draft 2019-09 and 2020-12
   - However, 2020-12 adds new keywords you may want to use

3. **New keywords available in 3.1:**
   - `dependentSchemas` (replaces OAS 3.0's patterned dependencies)
   - `prefixItems` (tuple validation)
   - `contains` with `minContains`/`maxContains`
   - `unevaluatedProperties` (dynamic property evaluation)
   - `exclusiveMinimum`/`exclusiveMaximum` now boolean (was numeric)

---

## Step-by-Step Migration

### Step 1: Validate Current Spec

```bash
oas-verify verify api-spec.yaml -o 3.0 --output report.json
```

Review any errors and fix them before migrating.

### Step 2: Update Version Field

Change `openapi: 3.0.x` to `openapi: 3.1.0`:

```yaml
openapi: 3.1.0
info:
  title: My API
  version: 1.0.0
```

### Step 3: Review $ref Usage

Check for `$ref` with siblings:

```bash
# OAS 3.0 validation (flag $ref siblings)
oas-verify verify api-spec.yaml -o 3.0 --strict
```

**If flagged:**
- Option A: Keep as-is (OAS 3.1 allows `summary`/`description` siblings)
- Option B: Convert to inline schema
- Option C: Move siblings to target schema

### Step 4: Update Schema Objects (Optional but Recommended)

Add `$schema` to root schemas:

```yaml
components:
  schemas:
    User:
      $schema: https://json-schema.org/draft/2020-12/schema
      type: object
      properties:
        # ...
```

### Step 5: Review New Features (Optional)

Consider adopting new OAS 3.1 features:

**Webhooks:**
```yaml
webhooks:
  newUser:
    post:
      requestBody:
        # ...
      responses:
        '200':
          description: Webhook processed
```

**Advanced JSON Schema:**
```yaml
components:
  schemas:
    Pet:
      dependentSchemas:
        # Require 'leash' if 'animalType' is 'dog'
        animalType:
          properties:
            animalType:
              enum: [dog]
          required: [leash]
```

### Step 6: Validate Migrated Spec

```bash
oas-verify verify api-spec.yaml -o 3.1
```

### Step 7: Compare Changes

```bash
oas-verify diff api-spec-3.0.yaml api-spec-3.1.yaml
```

Review breaking changes and additive changes.

### Step 8: Update Documentation

Update API docs to reflect:
- OAS 3.1 conformance
- Any new features adopted (webhooks, advanced schema validation)

---

## Migration Checklist

### Pre-Migration

- [ ] Run `oas-verify verify -o 3.0` on current spec
- [ ] Fix all OAS 3.0 validation errors
- [ ] Create backup of current spec
- [ ] Document current spec's feature usage (webhooks, $ref patterns, etc.)

### Core Migration

- [ ] Update `openapi` field to `3.1.0`
- [ ] Review all `$ref` usages for siblings
  - [ ] Decide: keep siblings or convert to inline
- [ ] Add `$schema` to root schemas (recommended)
- [ ] Run `oas-verify verify -o 3.1` on migrated spec
- [ ] Fix any 3.1 validation errors

### Post-Migration Validation

- [ ] Run `oas-verify diff` to compare versions
- [ ] Review breaking changes report
- [ ] Test spec with actual API implementation
- [ ] Update API documentation
- [ ] Update CI/CD pipelines to use OAS 3.1 validation
- [ ] Update tooling (codegen, docs, mocking) to OAS 3.1

### Optional Enhancements

- [ ] Add `webhooks` section if applicable
- [ ] Adopt new JSON Schema 2020-12 keywords
- [ ] Use `dependentSchemas` for conditional requirements
- [ ] Use `prefixItems` for array tuple validation
- [ ] Add `$schema` to all schemas
- [ ] Review schema `exclusiveMinimum`/`exclusiveMaximum` usage

---

## Common Pitfalls

### Pitfall 1: Forgetting Version Update

**Symptom:** Validation still runs in 3.0 mode

**Fix:** Explicitly set version in spec or use `-o 3.1` flag

```bash
# Wrong
oas-verify verify spec.yaml  # auto-detects

# Correct
oas-verify verify spec.yaml -o 3.1
```

### Pitfall 2: $ref Sibling Confusion

**Symptom:** Siblings ignored or validation warnings

**Fix:** Use only `summary` and `description` as siblings in 3.1

```yaml
# Wrong
$ref: '#/components/schemas/User'
example: { name: 'John' }  # Ignored

# Correct
$ref: '#/components/schemas/User'
summary: Reference to User schema  # Allowed
```

### Pitfall 3: JSON Schema Keyword Changes

**Symptom:** Schema validation behaves differently

**Fix:** Review Draft 2020-12 changes, especially:
- `exclusiveMinimum`/`exclusiveMaximum` are now boolean (not numeric)

```yaml
# OAS 3.0
minimum: 0
exclusiveMinimum: 1  # Exclusive min is 1

# OAS 3.1
minimum: 0
exclusiveMinimum: true  # Excludes 0
```

### Pitfall 4: Tool Compatibility

**Symptom:** Code generators or validators fail

**Fix:** Ensure tooling supports OAS 3.1:
- Swagger UI: v4.0+
- OpenAPI Generator: v6.0+
- oas-verify: v0.1+

---

## Tools and Automation

### oas-verify Commands

```bash
# Validate specific version
oas-verify verify spec.yaml -o 3.0
oas-verify verify spec.yaml -o 3.1

# Strict mode (WARN → ERROR)
oas-verify verify spec.yaml -o 3.1 --strict

# Compare specs
oas-verify diff spec-3.0.yaml spec-3.1.yaml

# Fingerprint for reproducibility
oas-verify fingerprint spec.yaml
```

### Automated Migration Script

```bash
#!/bin/bash
# migrate-to-3.1.sh

SPEC_FILE="${1:-openapi.yaml}"
BACKUP_FILE="${SPEC_FILE}.bak"
REPORT_FILE="migration-report.json"

# Step 1: Validate OAS 3.0
echo "Validating OAS 3.0..."
oas-verify verify "$SPEC_FILE" -o 3.0 --output report-3.0.json || {
    echo "Fix OAS 3.0 errors first"
    exit 1
}

# Step 2: Backup
echo "Creating backup..."
cp "$SPEC_FILE" "$BACKUP_FILE"

# Step 3: Update version
echo "Updating version to 3.1.0..."
sed -i 's/openapi: 3\.0\.[0-9]/openapi: 3.1.0/' "$SPEC_FILE"

# Step 4: Validate OAS 3.1
echo "Validating OAS 3.1..."
oas-verify verify "$SPEC_FILE" -o 3.1 --output report-3.1.json || {
    echo "Migration failed, restoring backup"
    mv "$BACKUP_FILE" "$SPEC_FILE"
    exit 1
}

# Step 5: Compare
echo "Comparing changes..."
oas-verify diff "$BACKUP_FILE" "$SPEC_FILE" --output "$REPORT_FILE"

echo "Migration complete! Report: $REPORT_FILE"
```

Usage:
```bash
chmod +x migrate-to-3.1.sh
./migrate-to-3.1.sh my-api.yaml
```

---

## Further Reading

- [OpenAPI 3.1.0 Specification](https://spec.openapis.org/oas/v3.1.0.html)
- [JSON Schema Draft 2020-12](https://json-schema.org/draft/2020-12/release-notes.html)
- [oas-verify CLI Documentation](../README.md)
- [How to Add Rules](./how-to-add-rule.md)
- [Torture Suite](../../oas-torture-suite/README.md)

---

## Getting Help

- **Issues:** [GitHub Issues](https://github.com/your-org/oas-verify/issues)
- **Discussions:** [GitHub Discussions](https://github.com/your-org/oas-verify/discussions)
- **Rule Catalog:** [oas-torture-suite/rules/](../../oas-torture-suite/rules/)
