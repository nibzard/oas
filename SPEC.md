Spec: OAS Verify and OAS Torture Suite

Status: Draft v0.1 (self‑standing)
Date: 2026‑01‑04
Primary hero claim: Most standards‑compliant OpenAPI validator, backed by a public Torture Suite (objective, reproducible, versioned).
Secondary leaderboards (tracked continuously): fastest validator; parses the most real‑world specs (APIs.guru corpus).

⸻

1) Executive summary

This project builds an open-source foundation for verifying the “tool layer” that modern software (and especially AI agents) relies on: OpenAPI descriptions.

The core insight (from our discussion) is verification economics:

AI (and humans) can cheaply produce changes, but reliability depends on verification.
When verification becomes cheap, automatic, and deterministic, you can safely scale production.

For agents, this becomes:
tool reliability is a first‑order constraint for agent reliability.

OpenAPI currently has many parsers/validators, but there is no single “Test262 for OpenAPI.” We will create a public Torture Suite composed from the OpenAPI spec’s normative requirements, the informational JSON Schemas, real-world corpora, and differential/fuzz-derived cases—then ship a tiny, very fast Rust validator that goes 100% green on that suite.

Two OSS artifacts:
	1.	oas-torture-suite/ — a versioned, public conformance battery (tests + harness + rationales + rule IDs).
	2.	oas-verify/ — a Rust library + CLI that aims to be the most standards‑compliant validator by passing the Torture Suite.

Commercialization (optional, later): open-core “Conformance Cloud” that adds history, policy gates, clustering, drift detection, and attestations.

⸻

2) Problem statement

2.1 Why this matters now
	•	OpenAPI is the lingua franca for describing HTTP APIs (human docs, SDKs, tests, agents).  ￼
	•	Toolchains are expanding: codegen, mocking, contract testing, drift detection, security scanning.
	•	AI agents increasingly treat OpenAPI as a tool contract (directly or via adapters). Tool failures → agent failures.

2.2 What’s broken today
	•	No single authoritative conformance suite for OpenAPI; implementations diverge.
	•	“Schema validation” is not enough. The OpenAPI spec explicitly makes the spec text normative; JSON Schemas hosted alongside are for informational purposes and may diverge.  ￼
	•	Real-world OpenAPI documents are messy (vendor quirks, legacy patterns, spec drift).

2.3 Desired outcome

A validator that:
	•	is deterministic and strict about normative requirements,
	•	provides machine-readable error codes and pointers,
	•	is backed by a public, versioned Torture Suite,
	•	becomes the reliability foundation for:
	•	OpenAPI change gating,
	•	tool ingestion pipelines (agents),
	•	drift detection,
	•	attestations and procurement-grade proof.

⸻

3) Goals and non-goals

3.1 Goals (OSS v0 → v1)

G1. Public Torture Suite that encodes normative requirements as executable tests, with rationales and stable IDs.
G2. Validator passes 100% of the Torture Suite for targeted OpenAPI versions.
G3. Deterministic output (same input → same canonical form/fingerprint/errors).
G4. CI-first UX: one binary + GitHub Action + JSON/SARIF output.
G5. Transparent compliance metrics: rule catalog coverage and suite pass rate, published nightly.
G6. Secondary leaderboards: performance and real-world corpus parse/validate coverage.

3.2 Non-goals (initially)
	•	Runtime traffic collection/drift detection (Phase 4+).
	•	Full contract testing framework (we integrate later).
	•	SDK/client generation.
	•	“Auto-fix PRs” as a default (possible later, but not needed to win Hero #2).

⸻

4) Definitions

4.1 “Standards-compliant”

For this project:
	•	Normative truth is the OpenAPI Specification text (MUST/SHALL/REQUIRED).  ￼
	•	JSON Schemas hosted on spec.openapis.org are informational (used as a baseline structural check, but not authoritative).  ￼
	•	Compliance is measured by:
	1.	Torture Suite pass rate, and
	2.	implemented coverage of a published Normative Rule Catalog.

4.2 “Tool layer”

A tool layer contract is:
	•	OpenAPI: endpoints, inputs, outputs, auth shape.
	•	(Later) Arazzo: sequences of calls and dependencies (workflows).  ￼

4.3 “Torture Suite”

A versioned test battery that includes:
	•	Valid (“should pass”) and invalid (“should fail”) documents/fragments,
	•	expected error codes/pointers,
	•	rationale and spec reference,
	•	version tags (OAS 3.0 / 3.1 / 3.2).

⸻

5) High-level architecture (OSS)

                +--------------------+
                |  oas-torture-suite |
                |  - cases/          |
                |  - rules/          |
                |  - harness/        |
                +---------+----------+
                          |
                          | runs against
                          v
+-------------------------+-------------------------+
|                      oas-verify                  |
|  +-----------+  +------------+  +-------------+ |
|  | Parser     |->| Normalizer |->| Canonicalizer| |
|  +-----------+  +------------+  +-------------+ |
|          |               |                 |     |
|          v               v                 v     |
|   +-------------+  +-------------+  +----------+ |
|   | Schema check |  | Rule engine |  | Reporter | |
|   +-------------+  +-------------+  +----------+ |
|          |               |                 |     |
|          +-------> $ref resolver <---------+     |
+--------------------------------------------------+


⸻

6) Repository layout

6.1 oas-torture-suite/ (public battery)

oas-torture-suite/
  README.md
  suite.yaml                 # suite metadata + scoring rules
  rules/
    oas30.rules.yaml
    oas31.rules.yaml
    oas32.rules.yaml
  cases/
    01-structure/
      OAS31.STRUCT.REQUIRED_INFO/
        openapi.yaml
        expect.json
        rationale.md
        tags.json
    02-refs/
    03-semantic-rules/
    04-schema-object/
    05-security/
    06-webhooks-callbacks-links/
    07-version-specific/
  harness/
    runner.rs|py|js           # reference runner + output normalizer
    adapters/                 # optional: run other validators for comparison
  corpora/
    apis-guru/                # scripts to fetch/pin corpus snapshot
  reports/
    nightly/                  # generated artifacts (ignored by default)

6.2 oas-verify/ (Rust lib + CLI)

oas-verify/
  README.md
  Cargo.toml
  src/
    lib.rs
    cli.rs
    parse/
    normalize/
    ref_resolve/
    schema_check/
    rules/
    canonicalize/
    fingerprint/
    report/
  tests/
    integration.rs            # minimal, most tests live in torture suite
  benches/
  .github/workflows/


⸻

7) Torture Suite specification (the core moat)

7.1 Test case contract

Each test case directory contains:
	•	openapi.yaml (or .json)
	•	expect.json
	•	rationale.md
	•	tags.json

7.1.1 expect.json schema

{
  "outcome": "PASS" | "FAIL",
  "oas": "3.0" | "3.1" | "3.2",
  "errors": [
    {
      "code": "OAS31.REF.CYCLE",
      "severity": "ERROR" | "WARN",
      "json_pointer": "/paths/~1pets/get/responses/200/content/application~1json/schema",
      "message_contains": ["cycle", "$ref"],
      "spec_ref": "OAS 3.1: <stable anchor id>",
      "notes": "short human explanation"
    }
  ]
}

Rules:
	•	PASS tests may still allow WARNs if explicitly permitted by suite.yaml.
	•	FAIL tests must specify at least one error code.
	•	message_contains is optional and only used to reduce false negatives.

7.1.2 tags.json

{
  "category": "refs",
  "area": ["ref", "json-pointer"],
  "severity": "error",
  "features": ["externalRef"],
  "real_world": false,
  "source": "handwritten" | "corpus" | "fuzz" | "differential",
  "versions": ["3.1"]
}

7.2 Normative Rule Catalog (published, versioned)

The suite is driven by a catalog of normative rules extracted from the spec text.

Each rule entry:

- id: OAS31.STRUCT.REQUIRED_INFO
  spec: oas-3.1
  spec_ref: "https://spec.openapis.org/oas/v3.1.0#info-object"
  level: MUST
  description: "OpenAPI document MUST contain an Info Object."
  implemented: false
  tests:
    pass: []
    fail: []

Process rule additions:
	1.	Add rule entry.
	2.	Add at least one PASS and one FAIL case referencing the rule ID.
	3.	Implement rule in validator.
	4.	Mark implemented: true.

This creates a measurable, non-handwavy “standards compliance” definition:
	•	“We implement X of the normative MUST/SHALL rules in the catalog.”
	•	“We pass 100% of the tests for implemented rules.”

7.3 Suite runner requirements

The runner:
	•	executes all cases under a target version (e.g., OAS 3.1),
	•	normalizes tool output into the expect.json error schema,
	•	produces:
	•	JUnit XML (optional),
	•	JSON summary,
	•	Markdown scoreboard.

7.4 Public leaderboards generated nightly

The suite produces 3 leaderboards:
	1.	Compliance leaderboard (primary): Torture Suite pass rate.
	2.	Performance leaderboard: time + peak RSS on suite and on a fixed corpus subset.
	3.	Real-world leaderboard: % of corpus parsed/validated with categorized outcomes.

⸻

8) oas-verify validator specification

8.1 Language choice

Rust (primary) for:
	•	single static binary distribution,
	•	speed (secondary leaderboard),
	•	safety and determinism.

8.2 Supported inputs
	•	YAML and JSON OpenAPI documents (YAML as a superset, converted into the JSON data model).
	•	Documents may be:
	•	single file, or
	•	multi-file with $ref (local by default, remote optional).

8.3 Determinism and safety (hard requirements)
	•	No network by default.
	•	External $ref fetching requires explicit allowlist (--allow-remote-ref https://…).
	•	Cycle detection for $ref.
	•	Hard limits (configurable):
	•	max document size,
	•	max $ref depth,
	•	max resolution count,
	•	parse timeouts (runner-enforced).

8.4 Validation pipeline

Load (YAML/JSON)
   |
   v
Detect OAS version
   |
   v
Normalize AST (lossless)
   |
   v
Resolve $ref (deterministic, cached)
   |
   +--> Informational schema validation (baseline)
   |
   +--> Normative rule engine (authoritative)
   |
   +--> Schema Object validation (dialect-aware)
   |
   v
Report + canonical output + fingerprint

8.4.1 Version handling
Targets:
	•	OAS 3.1 first (best ROI: JSON Schema alignment). OAS 3.1 aligns with JSON Schema Draft 2020-12.  ￼
	•	OAS 3.0 support next (separate dialect/rule set).
	•	OAS 3.2 added as tests + rules land (spec text remains authoritative vs JSON Schema).  ￼

8.5 Schema Object dialect rules
	•	OAS 3.1’s Schema Object uses modern JSON Schema semantics (Draft 2020‑12 alignment).  ￼
	•	The validator must be dialect aware:
	•	enforce appropriate metaschema/vocabulary expectations,
	•	provide explicit error codes for dialect mismatches.

8.6 Canonicalization and fingerprints

Two canonicalization outputs:
	1.	canon.json (deterministic representation of the entire OpenAPI document)
	2.	fingerprint.json (structured hashes)

Canonicalization rules:
	•	Convert YAML → JSON data model.
	•	Normalize $ref resolution (optional “fully dereferenced” view for tooling).
	•	Use a deterministic JSON canonicalization scheme (e.g., RFC 8785 / JCS) for stable hashing.

Fingerprint schema (v0):

{
  "tool": "oas-verify",
  "tool_version": "0.1.0",
  "oas_version": "3.1",
  "document_sha256": "hex...",
  "surface_sha256": "hex...",
  "operations": [
    {
      "id": "GET /pets",
      "sha256": "hex...",
      "path": "/pets",
      "method": "get"
    }
  ]
}

Rules:
	•	document_sha256 changes on any semantic change.
	•	surface_sha256 ignores non-functional fields (descriptions, examples) by default.

8.7 Error reporting contract

Every error must include:
	•	stable code (maps to Rule Catalog),
	•	severity,
	•	JSON Pointer to location (and optionally line/column),
	•	short message (human),
	•	optional spec reference.

Example:

{
  "code": "OAS31.STRUCT.MISSING_INFO",
  "severity": "ERROR",
  "json_pointer": "/info",
  "message": "Missing required Info Object."
}

Output formats:
	•	--format json (default in CI)
	•	--format text
	•	--format sarif (GitHub code scanning)

⸻

9) CLI specification

Binary name (working): oas-verify

9.1 Commands
	•	oas-verify verify <file>
Validates document and prints report.
	•	oas-verify canon <file>
Prints canonical JSON form.
	•	oas-verify fingerprint <file>
Emits fingerprint JSON.
	•	oas-verify suite --path <oas-torture-suite>
Runs Torture Suite locally against the binary.
	•	oas-verify bench --corpus apis-guru --sample stable-1k
Runs performance/corpus benchmarks.

9.2 Key flags
	•	--oas-version auto|3.0|3.1|3.2
	•	--strict (treat WARN as FAIL)
	•	--no-remote-refs (default)
	•	--allow-remote-ref <pattern>
	•	--max-ref-depth N
	•	--format json|text|sarif
	•	--output <path> (write report artifact)

⸻

10) Benchmarks and leaderboards

10.1 Compliance (primary)

Metric: % passing on Torture Suite for a given OAS version and suite release.

10.2 Performance (secondary)

Metric: wall time + peak memory for:
	•	Torture Suite run, and
	•	fixed corpus subset (e.g., 1,000 pinned specs).

10.3 Real-world coverage (secondary)

Metric: On a pinned APIs.guru snapshot:
	•	% successfully parsed,
	•	% validated with zero ERRORs,
	•	% failed (by top error codes),
	•	% unsupported/blocked due to remote refs.

Rationale: real-world specs expose ambiguity and ecosystem drift; public reporting builds credibility. (Corpus source: APIs.guru openapi-directory.)  ￼

⸻

11) Security considerations

Hard requirements:
	•	No network by default; explicit allowlist for remote refs.
	•	Prevent SSRF via ref resolution (allowlist patterns, disable private IP ranges if networking is enabled).
	•	Limit YAML features that can cause DoS (anchors, extremely deep nesting) via parser configuration and size limits.
	•	Deterministic, bounded $ref resolution.

⸻

12) Development process (JustHTML-style methodology)

12.1 Test-first, suite-driven
	•	New behavior begins as a Torture Suite case + rule entry.
	•	Validator changes only accepted if:
	•	suite remains green,
	•	new tests added,
	•	rule coverage updated.

12.2 AI-assisted build loop (encouraged)
	•	Use coding agents to implement a rule-by-rule engine quickly.
	•	The suite is the “gold oracle,” preventing ambiguity and regressions.

12.3 CI

For both repos:
	•	PR checks:
	•	formatting/lint,
	•	unit tests,
	•	Torture Suite subset,
	•	determinism check (same input twice yields byte-identical canonical output and fingerprint).

Nightly:
	•	full Torture Suite,
	•	leaderboards,
	•	corpus stats,
	•	publish to reports/nightly/ and update README badges.

⸻

13) Roadmap phases (toward “tool reliability is first-order for agent reliability”)

Phase 1 — OSS foundation (Hero #2 launch)
	•	Publish Torture Suite v0.1 (100–300 high-signal cases).
	•	oas-verify passes 100% for OAS 3.1 rules implemented.
	•	Public compliance + perf + corpus dashboards.

Phase 2 — Compatibility diffs and policy gates (still OSS-friendly)
	•	fingerprint diff → breaking/non-breaking changes.
	•	Stable “compat IDs” per operation/schema path.
	•	GitHub Action that blocks breaking changes unless acknowledged.

Phase 3 — Attestable artifacts (bridge to enterprise)
	•	Signed fingerprint bundles (SLSA-style attestations).
	•	“This release passed suite X under constraints Y.”

Phase 4 — Runtime conformance & drift (open-core / hosted)
	•	Validate observed traffic against OpenAPI.
	•	Detect drift: runtime ≠ contract.
	•	Minimize failing examples to smallest repro.

Phase 5 — Workflow/tool reliability (Arazzo)

Arazzo defines sequences of calls and dependencies; verifying Arazzo + OpenAPI together becomes “tool workflow reliability.”  ￼

Phase 6 — Agent platform integration
	•	“Tool ingestion pipeline”: verify an OpenAPI/Arazzo bundle before allowing an agent to use it.
	•	Reliability score and regression alerts for tools.
	•	Make tool reliability measurable, comparable, and enforceable.

⸻

14) Open-core commercialization (optional, designed from day 1)

OSS stays small and pure
	•	Torture Suite
	•	Validator + canonicalization + fingerprint
	•	CLI + GH Action

Paid/hosted adds org-scale verification economics
	•	Fingerprint registry + history
	•	Policy engine (“no breaking changes without approvals”)
	•	Failure clustering (“these 200 failures are 3 bugs”)
	•	Drift detection at scale (traffic ingestion)
	•	Attestations + audit logs
	•	Multi-tenant access controls, SLAs

⸻

15) Value to key ecosystems (why this matters to OpenAI/Anthropic/Stripe-like orgs)

Agent/model platforms
	•	Tools are APIs. APIs drift. Drift and ambiguity break agents.
	•	A verified OpenAPI (+ later Arazzo) bundle provides:
	•	preflight validation,
	•	deterministic tool contracts,
	•	compatibility gating over time,
	•	measurable tool reliability.

API-first platforms (e.g., payments, infra, developer platforms)
	•	Compatibility is brand trust.
	•	Fingerprints + gates reduce breaking changes and make versioning governable.
	•	Public compliance signals quality to developers and partners.

⸻

16) Acceptance criteria (what “done” means)

For the Hero #2 launch
	•	Torture Suite v0.1 published with:
	•	rule catalog,
	•	≥100 cases across categories,
	•	harness with deterministic reporting,
	•	nightly leaderboards.
	•	oas-verify:
	•	passes 100% of Torture Suite v0.1 for OAS 3.1 scope,
	•	produces stable error codes + pointers,
	•	produces deterministic canonical output and fingerprint,
	•	runs offline by default,
	•	ships as single binary releases for major OSes.

For credibility
	•	Publicly document:
	•	what “standards compliance” means (rule catalog),
	•	which OAS versions are supported,
	•	which features are intentionally restricted (remote refs by default).

⸻

Appendix A: Example Torture Suite case

cases/01-structure/OAS31.STRUCT.REQUIRED_INFO/
  openapi.yaml
  expect.json
  rationale.md
  tags.json

openapi.yaml (invalid: missing info)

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

Appendix B: References (normative anchors)

(Shown as code so they can be copied verbatim.)

OpenAPI Specification (normative): https://spec.openapis.org/oas/
OpenAPI 3.2.0 (normative vs informational schema note): https://spec.openapis.org/oas/v3.2.0.html
Upgrading 3.0 -> 3.1 (JSON Schema 2020-12 alignment): https://learn.openapis.org/upgrading/v3.0-to-v3.1.html
OpenAPI 3.1 release blog (alignment with JSON Schema 2020-12): https://www.openapis.org/blog/2021/02/18/openapi-specification-3-1-released
Arazzo Spec (workflows): https://spec.openapis.org/arazzo/latest.html
APIs.guru OpenAPI Directory: https://github.com/APIs-guru/openapi-directory


⸻

