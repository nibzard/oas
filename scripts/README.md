# Utility Scripts

Collection of scripts for corpus management, benchmarking, and automation.

## Corpus Scripts

### create-golden-sample.sh

Creates a deterministic golden sample list for stable benchmarking over time.

```bash
# Create golden sample list with 1000 specs
./scripts/create-golden-sample.sh --sample-size 1000

# Pin to specific APIs.guru commit for reproducibility
./scripts/create-golden-sample.sh \
  --sample-size 1000 \
  --commit-hash abc123def456 \
  --output corpus/golden-sample.txt
```

**Features:**
- Selects APIs deterministically (alphabetical sort)
- Pins to specific APIs.guru commit hash
- Generates list file with API_ID, VERSION, and OpenAPI URL
- Tracks provenance metadata
- Enables reproducible benchmarks over time

**Output:**
- `corpus/golden-sample.txt` - Golden sample list (version-controlled)

**Usage:**

```bash
# Step 1: Create golden sample list (do this once, commit to repo)
./scripts/create-golden-sample.sh \
  --sample-size 1000 \
  --commit-hash abc123def456

# Step 2: Download specs from golden list
./scripts/fetch-from-golden.sh \
  --list corpus/golden-sample.txt \
  --corpus-dir corpus/golden

# Step 3: Run benchmark on golden sample
./scripts/corpus-benchmark.sh --corpus-dir corpus/golden
```

The golden sample list should be committed to version control to ensure all team members and CI systems use the exact same 1k spec set for benchmarking.

### fetch-from-golden.sh

Downloads specs from a golden sample list.

```bash
./scripts/fetch-from-golden.sh \
  --list corpus/golden-sample.txt \
  --corpus-dir corpus/golden
```

**Features:**
- Downloads exactly the specs listed in golden sample file
- Validates JSON format
- Tracks download stats
- Generates metadata

### fetch-corpus-samples.sh

Downloads OpenAPI specifications from APIs.guru for benchmarking.

```bash
# Fetch latest 100 specs
./scripts/fetch-corpus-samples.sh --sample-size 100

# Pin to specific APIs.guru snapshot for reproducibility
./scripts/fetch-corpus-samples.sh --sample-size 100 --commit-hash abc123
```

**Features:**
- Fetches latest API list from APIs.guru
- Downloads OpenAPI specs for selected APIs
- Validates JSON/YAML format
- Writes corpus metadata with provenance
- Supports commit hash pinning for reproducible snapshots

**Commit Hash Pinning:**

To create a reproducible corpus snapshot, pin to a specific APIs.guru commit:

```bash
# Get commit hash from APIs.guru GitHub repo
# https://github.com/APIs-guru/openapi-directory/commits/master

# Fetch corpus pinned to that commit
./scripts/fetch-corpus-samples.sh \
  --sample-size 100 \
  --commit-hash abc123def456 \
  --corpus-dir corpus/pinned
```

The commit hash is stored in `corpus/metadata.json` for provenance tracking. This ensures the same API list is used across runs, making benchmarks reproducible over time.

**Output:**
- `corpus/*.json` - Downloaded spec files
- `corpus/metadata.json` - Fetch metadata including commit hash, timestamp, and counts

### normalize-corpus.sh

Removes duplicate specs by content hash.

```bash
./scripts/normalize-corpus.sh
```

**Features:**
- Calculates SHA256 hash of each spec
- Detects duplicates (same content, different files)
- Removes redundant files
- Generates duplicates report
- Deterministic file ordering

**Output:**
- `corpus/duplicates.json` - Duplicate detection report
- Updated `corpus/metadata.json`

### corpus-benchmark.sh

Validates all corpus specs and aggregates results.

```bash
./scripts/corpus-benchmark.sh --sample-size 100
```

**Features:**
- Runs oas-verify on all corpus files
- Parses validation errors by code
- Calculates valid/invalid ratios
- Generates error frequency report
- JSON output for CI/CD integration

**Output:**
- `reports/nightly/corpus.json` - Benchmark results with:
  - Total specs validated
  - Valid/invalid counts
  - Error code frequencies
  - Top error messages

## Differential Baseline Scripts

### baseline-comparison.sh

Compares oas-verify against other OpenAPI validators on the Torture Suite.

```bash
# Run comparison on subset of test cases
./scripts/baseline-comparison.sh --subset 50

# Custom output directory
./scripts/baseline-comparison.sh --subset 100 --output reports/comparison
```

**Features:**
- Runs Torture Suite against multiple validators
- Compares pass/fail rates
- Generates comparison table
- Demonstrates oas-verify's credibility

**Validators Supported:**
- oas-verify (our validator)
- openapi-spec-validator (Python)

**Output:**
- `reports/baseline/{validator}.json` - Per-validator results
- `reports/baseline/comparison.json` - Comparison table

**Purpose:**

Differential baselines show how oas-verify compares to other popular validators. This helps demonstrate:
- Higher accuracy (catching more real errors)
- Better compliance (following OAS spec strictly)
- Credibility (objective comparison data)

## Usage

### Local Development

```bash
# Fetch fresh corpus
./scripts/fetch-corpus-samples.sh --sample-size 100

# Normalize (remove duplicates)
./scripts/normalize-corpus.sh

# Run benchmark
./scripts/corpus-benchmark.sh --sample-size 100

# View results
jq '.' reports/nightly/corpus.json
```

### CI/CD Integration

All scripts are used by `.github/workflows/nightly.yml` for automated nightly benchmarks.

## Requirements

- `bash` 4.0+
- `curl` - For fetching from APIs.guru
- `jq` - For JSON processing
- `sha256sum` - For content hashing

## Exit Codes

- `0` - Success
- `1` - Error (missing inputs, network failures, etc.)
