# OpenAPI Corpus

This directory contains a sample of real-world OpenAPI specifications from APIs.guru, used for benchmarking oas-verify.

## Purpose

The corpus provides real-world OpenAPI specs to:
- Test validator performance on diverse, production APIs
- Identify common validation errors across the ecosystem
- Track oas-verify's effectiveness on actual specs
- Detect regressions in validation behavior

## Contents

- `*.json` - Downloaded OpenAPI specification files (gitignored)
- `metadata.json` - Corpus metadata (fetch date, source, counts)
- `duplicates.json` - Duplicate detection report

## Management

### Fetch Samples

Download a fresh corpus from APIs.guru:

```bash
./scripts/fetch-corpus-samples.sh --sample-size 100
```

Options:
- `--corpus-dir PATH` - Target directory (default: ./corpus)
- `--sample-size N` - Number of specs to download (default: 100)
- `--commit-hash HASH` - Pin to specific APIs.guru snapshot

### Normalize and Deduplicate

Remove duplicate specs by content hash:

```bash
./scripts/normalize-corpus.sh
```

This:
- Calculates SHA256 hash of each spec
- Removes duplicates (same content, different API/version)
- Writes `duplicates.json` report
- Updates `metadata.json`

### Run Benchmark

Validate all corpus specs and aggregate results:

```bash
./scripts/corpus-benchmark.sh --sample-size 100
```

This generates `reports/nightly/corpus.json` with:
- Total specs validated
- Valid vs invalid counts
- Error code frequency
- Top error messages

## Nightly Automation

The `.github/workflows/nightly.yml` workflow runs corpus benchmarks daily:
1. Fetches 100 specs from APIs.guru
2. Normalizes and deduplicates
3. Runs oas-verify on all specs
4. Commits `reports/nightly/corpus.json`

## Golden Sample List

For stable benchmarking over time, pin a specific APIs.guru snapshot:

```bash
# Pin to specific APIs.guru commit hash
COMMIT_HASH="abc123" ./scripts/fetch-corpus-samples.sh
```

Store the hash in `corpus/metadata.json` for reproducibility.

## Corpus Stats

Check current corpus size and composition:

```bash
jq '.' corpus/metadata.json
```

## License

Individual OpenAPI specifications retain their original licenses from APIs.guru and respective API providers.
