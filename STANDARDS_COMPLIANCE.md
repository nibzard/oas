# What "Standards-Compliant" Means Here

## Definition

**Standards-compliant** = Passing the Torture Suite, which is derived from the Rule Catalog, which is extracted from the normative OpenAPI Specification text.

## Three-Layer Model

```
┌─────────────────────────────────────────────────────┐
│  OpenAPI Specification (MUST/SHALL text)            │  ← Source of truth
├─────────────────────────────────────────────────────┤
│  Rule Catalog (stable IDs: OAS31.AREA.NAME)         │  ← Extracted normative rules
├─────────────────────────────────────────────────────┤
│  Torture Suite (PASS/FAIL test cases per rule)      │  ← Objective oracle
└─────────────────────────────────────────────────────┘
```

### Layer 1: OpenAPI Specification Text

The **normative requirements** in the OpenAPI Specification document (MUST, MUST NOT, SHALL, REQUIRED, SHOULD) are the authoritative source of truth.

**Example**: From [OAS 3.1.0 §Info Object](https://spec.openapis.org/oas/v3.1.0.html#info-object):

> "The `info` property is REQUIRED."

This is a normative MUST. Violating it means the document is not a valid OpenAPI document.

### Layer 2: Rule Catalog

The **Rule Catalog** extracts each normative requirement into a stable, testable rule:

```
OAS31.STRUCT.MISSING_INFO
  level: MUST
  spec_ref: https://spec.openapis.org/oas/v3.1.0.html#info-object
  description: The root `info` field is required
```

**Key principle**: Rule Catalog is **normative-first**. JSON Schemas are useful baseline checks, but they do not override the spec text.

### Layer 3: Torture Suite

The **Torture Suite** provides objective, reproducible test cases for each rule:

- `cases/OAS31.STRUCT.MISSING_INFO/FAIL/` → Document without `info` field → expect.json: `{"outcome": "FAIL"}`
- `cases/OAS31.STRUCT.MISSING_INFO/PASS/` → Valid minimal document → expect.json: `{"outcome": "PASS"}`

A validator is **standards-compliant** when it passes all Torture Suite tests.

## Normative vs Informational

| Type | Source | Weight in Torture Suite |
|------|--------|------------------------|
| **Normative** | Spec text MUST/SHALL | Primary (PASS/FAIL gates) |
| **Informational** | JSON Schemas | Secondary (baseline, not authoritative) |

**Why this distinction matters**: The OpenAPI JSON Schemas are useful structure validators, but they:
- Do not capture all normative requirements (e.g., "Reference Object MUST NOT contain siblings of $ref")
- May contain constraints that are not explicitly normative in the spec text
- Are versioned separately from the specification

Therefore, the Rule Catalog treats spec text as authoritative.

## Measuring Compliance

```
Compliance Score = (PASS / (PASS + FAIL)) × 100%
```

Example:
- Suite: 100 tests
- Validator passes: 97 tests
- **Compliance: 97%**

The failing 3 tests map to specific Rule IDs (e.g., `OAS31.REF.CYCLE_DETECTED`), enabling precise improvement targets.

## Public Receipts

Compliance claims are verifiable because:
1. Rule Catalog is published (stable IDs, spec refs)
2. Torture Suite is public (versioned, reproducible)
3. Harness produces deterministic summary.json
4. Anyone can re-run the suite and verify the score

This is the "JustHTML pattern": executable test suite as the source of truth.

## Related Documentation

- [RULE_ID_FORMAT.md](RULE_ID_FORMAT.md) — Rule ID structure
- [RFC.md §5.2: Rule Catalog](RFC.md#52-rule-catalog) — Normative requirements for the catalog
- [TODO.md §3: Rule Catalog](TODO.md#3-rule-catalog) — Implementation tasks
