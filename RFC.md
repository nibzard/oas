RFC: OAS Torture Suite and OAS Verify

Version: 0.1 (Draft)
Last updated: 2026‑01‑05
Primary objective (Hero claim): Achieve the highest publicly measured standards‑compliance for OpenAPI validation, backed by a public Torture Suite (executable, versioned, reproducible).
Secondary objectives: Become (1) fastest and (2) best real‑world coverage validator over time via public leaderboards.

⸻

0. Abstract

This RFC specifies two open-source artifacts:
	1.	oas-torture-suite — a public, versioned conformance battery for OpenAPI documents, including:

	•	a normative rule catalog (stable IDs),
	•	test cases with expected outcomes,
	•	rationales referencing spec sections,
	•	an execution harness that produces standardized reports and leaderboards.

	2.	oas-verify — a small, deterministic, security-conscious OpenAPI validator (Rust library + single static binary CLI) designed to pass 100% of the Torture Suite cases for the supported OpenAPI versions.

This foundation is the first phase of a broader vision: standardize and verify the tool layer (OpenAPI + workflow specs + runtime evidence), because tool reliability becomes a first-order constraint for AI agent reliability.

⸻

1. Motivation

1.1 The verification economics problem

Modern development (and especially AI-assisted development) makes production cheap, but correctness depends on verification. Verification is often the bottleneck.

A public, comprehensive, deterministic test suite converts “is this correct?” from subjective debate into executable ground truth. This is the “JustHTML pattern”: suite‑driven correctness and rapid iteration.

1.2 Why OpenAPI is the best initial wedge

OpenAPI sits at the boundary between:
	•	platform APIs and customer integrations,
	•	generated SDKs,
	•	contract testing,
	•	drift detection,
	•	agent “tool definitions.”

It is widely adopted, and implementations diverge. OpenAPI also has a key nuance: JSON Schemas are useful baseline structure checks, but the spec text is authoritative (normative), while schemas are not guaranteed to encode every normative requirement.

⸻

2. Scope

2.1 In scope (v0 → v1)
	•	Offline validation of OpenAPI documents (YAML/JSON).
	•	Deterministic $ref resolution (local by default; remote behind explicit allowlist).
	•	Normative rule enforcement via a published rule catalog.
	•	Dialect-aware handling for Schema Object semantics (especially for OpenAPI 3.1’s JSON Schema alignment).
	•	Canonicalization and fingerprinting for reproducible diffs and future policy gating.
	•	Public conformance and performance reporting via Torture Suite harness.

2.2 Out of scope initially
	•	Runtime traffic ingestion and drift detection (future Phase 4).
	•	Full contract testing framework (we aim to integrate later, not replace).
	•	SDK generation.
	•	Automatic patch application (may exist as optional suggestions later; never default).

⸻

3. Terminology and normative language

3.1 Normative keywords

The keywords MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY are to be interpreted as described in RFC 2119.

3.2 Terms
	•	OAS: OpenAPI Specification.
	•	Document: An OpenAPI document (YAML or JSON) representing an API contract.
	•	Normative requirement: A MUST/SHALL/REQUIRED constraint in the OAS text.
	•	Rule Catalog: A versioned list of normative requirements with stable identifiers and references.
	•	Torture Suite: A versioned set of test cases that map to Rule Catalog entries, including expected outcomes.
	•	Fingerprint: A deterministic summary artifact (hashes + identifiers) representing the document surface and components.

⸻

4. System overview

4.1 Components

+--------------------+        +--------------------+
| oas-torture-suite  |  runs  |     oas-verify      |
|  - rules catalog   +------->|  parse/validate/... |
|  - cases + expects |        |  report/canon/fp    |
|  - harness + CI    |        +--------------------+
+--------------------+

4.2 Design principles
	•	Determinism first: same input must yield byte-identical canonical output and fingerprint.
	•	Offline-by-default: no network access unless explicitly allowed.
	•	Normative-first: spec text requirements drive correctness; schemas assist but do not override.
	•	Public receipts: publish suite + harness + leaderboards so claims are verifiable.

⸻

5. oas-torture-suite specification

5.1 Repository requirements

TS-REQ-001: The Torture Suite repository MUST be usable independently of oas-verify.
TS-REQ-002: The Torture Suite MUST include:
	•	Rule Catalog files by OAS version (at minimum 3.1 initially),
	•	test case directories with standardized file names,
	•	a runner/harness that produces normalized machine-readable outputs,
	•	documentation describing scoring and reporting.

TS-REQ-003: The Torture Suite MUST be versioned and released (tags). Each release MUST pin:
	•	rule catalog snapshot,
	•	test corpus snapshot identifiers (if used),
	•	harness version.

5.2 Rule Catalog

TS-REQ-010: Each normative rule MUST have:
	•	stable id,
	•	oas_version,
	•	level (MUST/SHOULD),
	•	spec_ref (URL/anchor),
	•	human description,
	•	status (proposed | active | deprecated),
	•	mapping to at least one PASS and one FAIL test (once active).

Rule ID format
TS-REQ-011: Rule IDs MUST be stable and structured:

OAS{MAJOR}{MINOR}.{AREA}.{RULE_NAME}

Examples:
	•	OAS31.STRUCT.MISSING_INFO
	•	OAS31.REF.CYCLE_DETECTED
	•	OAS31.SCHEMA.DIALECT_MISMATCH

5.3 Test case format

TS-REQ-020: Each test case MUST be a directory with:
	•	openapi.yaml or openapi.json
	•	expect.json
	•	rationale.md
	•	tags.json

TS-REQ-021: expect.json MUST match the schema in Appendix A.
TS-REQ-022: Each FAIL test MUST specify at least one expected error code.
TS-REQ-023: Each test MUST reference one or more Rule IDs in tags.json and/or expect.json.

5.4 Harness / runner

TS-REQ-030: The harness MUST:
	•	execute tests deterministically,
	•	normalize validator output into a standardized “observed result” schema,
	•	compare observed vs expected outcomes,
	•	emit:
	•	summary.json (counts + pass rate),
	•	failures.json (detailed mismatches),
	•	optional JUnit XML,
	•	optional Markdown leaderboard snippet.

TS-REQ-031: The harness MUST support running subsets by:
	•	OAS version,
	•	category,
	•	specific Rule ID(s),
	•	“corpus” group.

5.5 Corpus integration (real-world coverage)

TS-REQ-040: The suite MAY integrate a pinned snapshot of a real-world corpus (e.g., APIs.guru OpenAPI directory).
TS-REQ-041: Corpus results MUST NOT be treated as normative correctness by default. Corpus is used to:
	•	measure ecosystem coverage,
	•	generate candidate cases,
	•	track regressions in the wild.

⸻

6. oas-verify specification

6.1 Product shape

V-REQ-001: oas-verify MUST ship as:
	•	a Rust library crate, and
	•	a single static binary CLI release for major OS targets.

V-REQ-002: The CLI MUST support:
	•	validation (verify),
	•	canonicalization (canon),
	•	fingerprint emission (fingerprint),
	•	suite execution (suite).

6.2 Determinism

V-REQ-010: Given identical input bytes and identical configuration, oas-verify MUST produce:
	•	identical report JSON (ordering + numeric formatting),
	•	identical canonical JSON,
	•	identical fingerprint output.

V-REQ-011: oas-verify MUST not depend on:
	•	wall clock time,
	•	environment locale,
	•	non-deterministic hashing,
unless explicitly included as non-default metadata fields.

6.3 Offline-by-default and $ref resolution

V-REQ-020: Network access MUST be disabled by default.
V-REQ-021: Remote $ref resolution MUST require explicit allowlisting.
V-REQ-022: $ref resolution MUST detect cycles and MUST enforce configurable bounds:
	•	max depth,
	•	max total resolutions,
	•	max document size.

V-REQ-023: $ref resolution behavior MUST be deterministic with respect to:
	•	traversal order,
	•	caching,
	•	error ordering.

6.4 Validation pipeline

oas-verify validation is the composition of:
	1.	Parsing (YAML/JSON → internal representation)
	2.	Normalization (lossless, stable ordering where relevant)
	3.	Informational schema checks (optional baseline)
	4.	Normative rule engine (authoritative)
	5.	Schema Object dialect handling (OAS 3.1 alignment; explicit dialect mismatches)
	6.	Reporting (stable codes + JSON Pointers)

V-REQ-030: The normative rule engine MUST be the source of truth for Torture Suite pass/fail (not the informational schemas).

6.5 Error model

V-REQ-040: Every reported issue MUST include:
	•	stable code (Rule ID or tool-specific subcode),
	•	severity (ERROR/WARN/INFO),
	•	json_pointer (RFC 6901 pointer),
	•	short human message.

V-REQ-041: The validator SHOULD include spec_ref where available.

6.6 Canonicalization

V-REQ-050: oas-verify canon MUST emit deterministic canonical JSON using a documented canonicalization method (e.g., JSON Canonicalization Scheme, RFC 8785).
V-REQ-051: Canonicalization MUST preserve semantic meaning; it MUST NOT:
	•	delete unknown extension fields (x-...),
	•	rewrite values beyond normalization (e.g., number formatting only if canonicalization requires).

6.7 Fingerprints

V-REQ-060: oas-verify fingerprint MUST output a deterministic fingerprint JSON (schema in Appendix A).
V-REQ-061: Fingerprints MUST include:
	•	tool version,
	•	OAS version,
	•	stable document hash,
	•	stable "surface" hash (excluding non-functional metadata by default),
	•	per-operation identifiers and hashes (method + path).

V-REQ-062: Fingerprints MUST be stable across:
	•	YAML vs JSON formatting differences,
	•	key ordering differences,
	•	whitespace differences.

6.8 Canonicalization method

V-REQ-070: oas-verify MUST use RFC 8785 (JSON Canonicalization Scheme, JCS) for canonical JSON output.

Decision rationale:
	•	RFC 8785 is an IETF standard with broad implementer consensus
	•	Provides deterministic serialization (key ordering, whitespace, number formatting)
	•	Widely adopted in security-sensitive contexts (JWTs, signatures)
	•	Available as battle-tested libraries in Rust and other languages

V-REQ-071: Canonicalization algorithm:
	•	Serialize to UTF-8 JSON
	•	Apply RFC 8785 rules:
		- Object keys sorted lexicographically by UTF-8 code unit
		- No whitespace between tokens (except required within strings)
		- Numbers formatted per RFC 8785 (no trailing zeros, exponential notation for large/small values)
		- Unicode strings normalized to NFC (if normalization is performed)
	•	UTF-8 encode the result

V-REQ-072: Canonicalization MUST preserve:
	•	All extension fields (x-*)
	•	All unknown fields (not defined in OpenAPI spec)
	•	Semantic meaning of values (only structural normalization)

V-REQ-073: The "surface" model for fingerprinting excludes:
	•	`description` fields at all levels
	•	`summary` fields
	•	`example` and `examples` fields
	•	`externalDocs` objects
	•	Top-level `tags` array (but `tags` references within operations are preserved)

This enables detecting functional changes while ignoring documentation-only updates.

⸻

7. CLI specification

7.1 Commands

CLI-REQ-001: The CLI MUST implement:
	•	oas-verify verify <path>
	•	oas-verify canon <path>
	•	oas-verify fingerprint <path>
	•	oas-verify suite --suite-path <path> [filters...]
	•	oas-verify bench --corpus <name> --sample <name>

7.2 Flags

CLI-REQ-010: The following flags MUST exist (names may be finalized, behavior is normative):
	•	--oas-version auto|3.0|3.1|3.2
	•	--format json|text|sarif
	•	--strict (WARN becomes FAIL)
	•	--no-remote-refs (default true)
	•	--allow-remote-ref <pattern> (repeatable)
	•	--max-ref-depth N
	•	--max-ref-count N
	•	--max-bytes N

⸻

8. Reporting and CI integration

8.1 Output formats

REP-REQ-001: JSON output MUST be the canonical machine-readable format.
REP-REQ-002: SARIF output SHOULD be supported for GitHub code scanning use cases.

8.2 GitHub Action

CI-REQ-001: A first-party GitHub Action SHOULD exist that:
	•	runs oas-verify verify on PR changes,
	•	posts a summary comment,
	•	uploads artifacts (report JSON, canonical JSON, fingerprint),
	•	fails the check when ERRORs exist.

⸻

9. Benchmarks and leaderboards

9.1 Compliance leaderboard (primary)

B-REQ-001: The project MUST publish a “compliance score” per suite release:
	•	% PASS and
	•	list of failing Rule IDs.

B-REQ-002: The Hero claim is supported by:
	•	publicly reproducible suite results
	•	optional “baseline” runs against other validators (run by harness adapters).
These comparisons MUST be clearly labeled as best-effort and version-pinned to avoid misleading claims.

9.2 Performance leaderboard (secondary)

B-REQ-010: The project SHOULD publish:
	•	total time,
	•	peak RSS (if available),
for suite runs and a pinned corpus sample.

9.3 Real-world coverage leaderboard (secondary)

B-REQ-020: The project SHOULD publish corpus coverage results:
	•	% parsed,
	•	% validated with zero ERRORs,
	•	top N error codes by frequency.

⸻

10. Security model

SEC-REQ-001: Network access MUST be off by default.
SEC-REQ-002: If remote refs are enabled, the resolver MUST support allowlists and MUST prevent unsafe fetches (e.g., SSRF into private IP ranges).
SEC-REQ-003: The validator MUST enforce resource bounds to mitigate DoS:
	•	size limits,
	•	depth limits,
	•	resolution count limits.

⸻

11. Version support policy

VER-REQ-001: OAS 3.1 MUST be the first fully supported version.
VER-REQ-002: OAS 3.0 and 3.2 MAY be added via separate rule catalogs and test categories.
VER-REQ-003: Each suite release MUST state:
	•	which OAS versions are covered,
	•	which rules are active,
	•	which known gaps exist.

⸻

12. Roadmap phases (toward “tool layer verification”)

Phase 1: Launch (Hero #2)
	•	Torture Suite v0.1 with rule catalog + high-signal cases.
	•	oas-verify passes 100% of v0.1 for OAS 3.1 scope.
	•	Nightly compliance report published.

Phase 2: Compatibility diffs and policy gates (OSS)
	•	fingerprint diff identifies breaking changes deterministically.
	•	Optional “policy file” for “no breaking changes without acknowledgement.”

Phase 3: Attestations (bridge to enterprise)
	•	Signed fingerprint bundles for release provenance.

Phase 4: Runtime conformance and drift (open-core candidate)
	•	Validate real traffic vs contract (drift detection).
	•	Generate minimized repro examples.

Phase 5: Workflow/tool verification (Arazzo)
	•	Verify multi-call workflows and dependencies via Arazzo.

Phase 6: Agent integrations
	•	Tool ingestion pipeline: verify tool contracts before agents use them.
	•	Tool reliability score over time.

⸻

13. Open-core boundary (if commercializing later)

13.1 Always OSS
	•	Torture Suite (tests + harness + rule catalog)
	•	Validator + canonicalization + fingerprints
	•	CI action

13.2 Paid/hosted candidates
	•	Fingerprint registry + history dashboards
	•	Org policy gates + approvals workflow
	•	Failure clustering and regression bisection
	•	Large-scale drift detection from traffic
	•	Audit logs + SLAs

⸻

14. Launch acceptance criteria

LAUNCH-REQ-001: Torture Suite release v0.1 MUST include:
	•	rule catalog (OAS 3.1),
	•	≥100 tests spanning structure/refs/semantic rules/schema object/security,
	•	harness producing standardized JSON reports.

LAUNCH-REQ-002: oas-verify MUST:
	•	pass 100% of Torture Suite v0.1 (OAS 3.1 scope),
	•	produce stable error codes + JSON pointers,
	•	be deterministic,
	•	run offline by default,
	•	ship binary releases.

LAUNCH-REQ-003: Public README MUST include:
	•	“What standards-compliant means” (rule catalog approach),
	•	suite version, pass rate, and how to reproduce results,
	•	explicit limitations (e.g., remote refs default off).

⸻

Appendix A: Schemas

A.1 expect.json (Torture Suite)

{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OAS Torture Suite Expectation",
  "type": "object",
  "required": ["outcome", "oas"],
  "properties": {
    "outcome": { "enum": ["PASS", "FAIL"] },
    "oas": { "enum": ["3.0", "3.1", "3.2"] },
    "errors": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["code", "severity", "json_pointer"],
        "properties": {
          "code": { "type": "string" },
          "severity": { "enum": ["ERROR", "WARN", "INFO"] },
          "json_pointer": { "type": "string" },
          "message_contains": {
            "type": "array",
            "items": { "type": "string" }
          },
          "spec_ref": { "type": "string" },
          "notes": { "type": "string" }
        },
        "additionalProperties": false
      }
    }
  },
  "additionalProperties": false
}

A.2 fingerprint.json (oas-verify output)

{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "OAS Verify Fingerprint",
  "type": "object",
  "required": ["tool", "tool_version", "oas_version", "document_sha256", "surface_sha256", "operations"],
  "properties": {
    "tool": { "type": "string" },
    "tool_version": { "type": "string" },
    "oas_version": { "enum": ["3.0", "3.1", "3.2"] },
    "document_sha256": { "type": "string" },
    "surface_sha256": { "type": "string" },
    "operations": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["id", "sha256", "path", "method"],
        "properties": {
          "id": { "type": "string" },
          "sha256": { "type": "string" },
          "path": { "type": "string" },
          "method": { "type": "string" }
        },
        "additionalProperties": false
      }
    }
  },
  "additionalProperties": false
}


⸻

Appendix B: Example test case layout

cases/01-structure/OAS31.STRUCT.MISSING_INFO/
  openapi.yaml
  expect.json
  rationale.md
  tags.json

openapi.yaml (invalid)

openapi: 3.1.0
paths: {}

expect.json

{
  "outcome": "FAIL",
  "oas": "3.1",
  "errors": [
    {
      "code": "OAS31.STRUCT.MISSING_INFO",
      "severity": "ERROR",
      "json_pointer": "/info",
      "message_contains": ["Info"]
    }
  ]
}


⸻

Appendix C: External references (copy/paste)

OpenAPI Specification (normative): https://spec.openapis.org/oas/
OpenAPI 3.2.0: https://spec.openapis.org/oas/v3.2.0.html
Upgrading 3.0 -> 3.1 (JSON Schema alignment): https://learn.openapis.org/upgrading/v3.0-to-v3.1.html
OpenAPI 3.1 release blog: https://www.openapis.org/blog/2021/02/18/openapi-specification-3-1-released
Arazzo (workflows): https://spec.openapis.org/arazzo/latest.html
APIs.guru OpenAPI directory: https://github.com/APIs-guru/openapi-directory

