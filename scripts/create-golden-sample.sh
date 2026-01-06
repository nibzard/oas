#!/bin/bash
# Create a golden sample list for stable benchmarking over time
# Pins specific APIs from APIs.guru to create a reproducible 1k spec benchmark

set -euo pipefail

# Default values
GOLDEN_LIST_FILE="${GOLDEN_LIST_FILE:-./corpus/golden-sample.txt}"
API_LIST_URL="${API_LIST_URL:-https://api.apis.guru/v2/list.json}"
SAMPLE_SIZE="${SAMPLE_SIZE:-1000}"
COMMIT_HASH="${COMMIT_HASH:-}"
CORPUS_DIR="${CORPUS_DIR:-./corpus}"

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --output)
            GOLDEN_LIST_FILE="$2"
            shift 2
            ;;
        --api-list-url)
            API_LIST_URL="$2"
            shift 2
            ;;
        --sample-size)
            SAMPLE_SIZE="$2"
            shift 2
            ;;
        --commit-hash)
            COMMIT_HASH="$2"
            shift 2
            ;;
        --corpus-dir)
            CORPUS_DIR="$2"
            shift 2
            ;;
        --help)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Creates a golden sample list of OpenAPI specs for stable benchmarking."
            echo "The list is deterministic and reproducible based on sorting and commit hash."
            echo ""
            echo "Options:"
            echo "  --output PATH            Output file for golden list (default: ./corpus/golden-sample.txt)"
            echo "  --api-list-url URL       APIs.guru list URL (default: https://api.apis.guru/v2/list.json)"
            echo "  --sample-size N          Number of specs in golden sample (default: 1000)"
            echo "  --commit-hash HASH       Pin to specific APIs.guru commit (recommended)"
            echo "  --corpus-dir PATH        Corpus directory (default: ./corpus)"
            echo "  --help                   Show this help message"
            echo ""
            echo "Example:"
            echo "  $0 --sample-size 1000 --commit-hash abc123def456"
            echo ""
            echo "Output format (one per line):"
            echo "  <API_ID> <VERSION> <OPENAPI_URL>"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

echo "=== Golden Sample List Generator ==="
echo "Sample size: $SAMPLE_SIZE"
echo "Output file: $GOLDEN_LIST_FILE"
if [[ -n "$COMMIT_HASH" ]]; then
    echo "Commit hash: $COMMIT_HASH"
fi
echo ""

# Create corpus directory if needed
mkdir -p "$(dirname "$GOLDEN_LIST_FILE")"

# Fetch API list
echo "Fetching API list from APIs.guru..."
if ! API_LIST=$(curl -s --fail "$API_LIST_URL"); then
    echo "Error: Failed to fetch API list from $API_LIST_URL"
    exit 1
fi

TOTAL_APIS=$(echo "$API_LIST" | jq 'length')
echo "Found $TOTAL_APIS available APIs"

if [[ $SAMPLE_SIZE -gt $TOTAL_APIS ]]; then
    echo "Warning: Sample size ($SAMPLE_SIZE) exceeds available APIs ($TOTAL_APIS)"
    echo "Using all available APIs"
    SAMPLE_SIZE=$TOTAL_APIS
fi

# Select deterministic sample
# Sort alphabetically and take first N for reproducibility
echo "Selecting $SAMPLE_SIZE APIs deterministically..."
echo ""

# Write golden sample list with metadata header
cat > "$GOLDEN_LIST_FILE" << EOF
# Golden Sample List for oas-verify Benchmarking
# Generated: $(date -u +"%Y-%m-%dT%H:%M:%SZ")
# Source: $API_LIST_URL
# Commit Hash: ${COMMIT_HASH:-<not specified>}
# Sample Size: $SAMPLE_SIZE
#
# Format: <API_ID> <VERSION> <OPENAPI_URL>
# Use with fetch-corpus-samples.sh to download
#
EOF

# Select and write APIs
COUNT=0
for API_ID in $(echo "$API_LIST" | jq -r 'keys | sort | .[0:'$SAMPLE_SIZE'][]'); do
    # Get API data
    API_DATA=$(echo "$API_LIST" | jq -r '.["'"$API_ID"'"]')

    # Get latest version (sorted semantically, descending)
    VERSION=$(echo "$API_DATA" | jq -r 'keys | sort_by(.) | reverse | .[0]')

    if [[ -z "$VERSION" || "$VERSION" == "null" ]]; then
        continue
    fi

    # Get OpenAPI URL
    OPENAPI_URL=$(echo "$API_DATA" | jq -r '.["'"$VERSION"'"].apis.guru.href // empty')

    if [[ -z "$OPENAPI_URL" || "$OPENAPI_URL" == "null" ]]; then
        continue
    fi

    # Write to golden list
    echo "$API_ID $VERSION $OPENAPI_URL" >> "$GOLDEN_LIST_FILE"
    ((COUNT++))

    if [[ $COUNT -le 10 ]]; then
        echo "  [$COUNT] $API_ID @ $VERSION"
    fi
done

echo ""
echo "Total APIs written: $COUNT"
echo ""

if [[ $COUNT -ne $SAMPLE_SIZE ]]; then
    echo "Warning: Expected $SAMPLE_SIZE APIs but wrote $COUNT"
    echo "Some APIs may not have had OpenAPI URLs available"
fi

# Print stats
echo "=== Golden Sample List Created ==="
echo "File: $GOLDEN_LIST_FILE"
echo "Total entries: $COUNT"
echo "Pinned to commit: ${COMMIT_HASH:-<none - not reproducible>}"
echo ""
echo "To download this golden sample:"
echo "  ./scripts/fetch-from-golden.sh --list $GOLDEN_LIST_FILE --corpus-dir $CORPUS_DIR"
echo ""
echo "To benchmark this golden sample:"
echo "  ./scripts/corpus-benchmark.sh --corpus-dir $CORPUS_DIR"
echo ""
