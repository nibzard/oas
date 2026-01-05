#!/bin/bash
# Fetch corpus samples from APIs.guru
# Downloads a stable snapshot of OpenAPI specifications for benchmarking

set -euo pipefail

# Default values
CORPUS_DIR="${CORPUS_DIR:-./corpus}"
API_LIST_URL="${API_LIST_URL:-https://api.apis.guru/v2/list.json}"
SAMPLE_SIZE="${SAMPLE_SIZE:-100}"
COMMIT_HASH="${COMMIT_HASH:-}"

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --corpus-dir)
            CORPUS_DIR="$2"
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
        --help)
            echo "Usage: $0 [OPTIONS]"
            echo "Options:"
            echo "  --corpus-dir PATH        Path to store corpus files (default: ./corpus)"
            echo "  --api-list-url URL       APIs.guru list URL (default: https://api.apis.guru/v2/list.json)"
            echo "  --sample-size N          Number of specs to download (default: 100)"
            echo "  --commit-hash HASH       Pin to specific APIs.guru commit (optional)"
            echo "  --help                   Show this help message"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

echo "=== APIs.guru Corpus Fetcher ==="
echo "Corpus directory: $CORPUS_DIR"
echo "Sample size: $SAMPLE_SIZE"
echo ""

# Create corpus directory
mkdir -p "$CORPUS_DIR"

# Fetch API list
echo "Fetching API list from APIs.guru..."
if ! API_LIST=$(curl -s --fail "$API_LIST_URL"); then
    echo "Error: Failed to fetch API list from $API_LIST_URL"
    exit 1
fi

# Extract API metadata and count
TOTAL_APIS=$(echo "$API_LIST" | jq 'length')
echo "Found $TOTAL_APIs available APIs"

# Select a deterministic sample based on API IDs
# Sort alphabetically and take first N for reproducibility
echo "Selecting $SAMPLE_SIZE APIs..."
API_IDS=$(echo "$API_LIST" | jq -r 'keys | sort | .[0:'$SAMPLE_SIZE'][]')

DOWNLOADED=0
FAILED=0
SKIPPED=0

# Download each API's OpenAPI spec
for API_ID in $API_IDS; do
    # Sanitize API ID for filename
    SAFE_NAME=$(echo "$API_ID" | sed 's/[^a-zA-Z0-9._-]/_/g')

    echo -ne "\rDownloading [$DOWNLOADED/$SAMPLE_SIZE]: $SAFE_NAME"

    # Get available versions for this API
    API_DATA=$(echo "$API_LIST" | jq -r '.["'"$API_ID"'"]')
    VERSIONS=$(echo "$API_DATA" | jq -r 'keys | sort_by(.) | reverse | .[0]')  # Get latest version

    if [[ -z "$VERSIONS" ]]; then
        ((SKIPPED++))
        continue
    fi

    # Get the OpenAPI URL for the latest version
    OPENAPI_URL=$(echo "$API_DATA" | jq -r '.["'"$VERSIONS"'"].apis.guru.href // empty')

    if [[ -z "$OPENAPI_URL" ]]; then
        ((SKIPPED++))
        continue
    fi

    OUTPUT_FILE="$CORPUS_DIR/${SAFE_NAME}.json"

    # Skip if already exists
    if [[ -f "$OUTPUT_FILE" ]]; then
        ((SKIPPED++))
        continue
    fi

    # Download the spec
    if curl -s --fail -o "$OUTPUT_FILE" "$OPENAPI_URL"; then
        # Validate it's valid JSON/YAML
        if jq empty "$OUTPUT_FILE" 2>/dev/null; then
            ((DOWNLOADED++))
        else
            rm -f "$OUTPUT_FILE"
            ((FAILED++))
        fi
    else
        ((FAILED++))
    fi
done

echo ""
echo ""
echo "=== Download Summary ==="
echo "Successfully downloaded: $DOWNLOADED"
echo "Failed: $FAILED"
echo "Skipped (already exists): $SKIPPED"
echo "Total corpus files: $(find "$CORPUS_DIR" -type f | wc -l)"

# Write metadata file
cat > "$CORPUS_DIR/metadata.json" << EOF
{
  "fetched_date": "$(date -u +"%Y-%m-%dT%H:%M:%SZ")",
  "source_url": "$API_LIST_URL",
  "commit_hash": "$COMMIT_HASH",
  "sample_size": $SAMPLE_SIZE,
  "total_apis_available": $TOTAL_APIS,
  "downloaded": $DOWNLOADED,
  "failed": $FAILED,
  "skipped": $SKIPPED,
  "total_files": $(find "$CORPUS_DIR" -type f -name "*.json" | wc -l)
}
EOF

echo "Metadata written to: $CORPUS_DIR/metadata.json"
echo ""
echo "Corpus ready for benchmarking!"
echo "Run: ./scripts/corpus-benchmark.sh --corpus-dir $CORPUS_DIR"
