# Utility Scripts

Collection of scripts for corpus management, benchmarking, and automation.

## Corpus Scripts

### fetch-corpus-samples.sh

Downloads OpenAPI specifications from APIs.guru for benchmarking.

```bash
./scripts/fetch-corpus-samples.sh --sample-size 100
```

**Features:**
- Fetches latest API list from APIs.guru
- Downloads OpenAPI specs for selected APIs
- Validates JSON/YAML format
- Writes corpus metadata
- Supports commit hash pinning

**Output:**
- `corpus/*.json` - Downloaded spec files
- `corpus/metadata.json` - Fetch metadata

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
