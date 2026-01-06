#!/bin/bash
# Fetch specs from a golden sample list
# Downloads exactly the specs listed in a golden sample file

set -euo pipefail

# Default values
GOLDEN_LIST_FILE="${GOLDEN_LIST_FILE:-./corpus/golden-sample.txt}"
CORPUS_DIR="${CORPUS_DIR:-./corpus}"

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --list)
            GOLDEN_LIST_FILE="$2"
            shift 2
            ;;
        --corpus-dir)
            CORPUS_DIR="$2"
            shift 2
            ;;
        --help)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Downloads OpenAPI specs from a golden sample list."
            echo ""
            echo "Options:"
            echo "  --list PATH              Golden sample list file (default: ./corpus/golden-sample.txt)"
            echo "  --corpus-dir PATH        Output directory for specs (default: ./corpus)"
            echo "  --help                   Show this help message"
            echo ""
            echo "Example:"
            echo "  $0 --list corpus/golden-sample.txt --corpus-dir corpus/golden"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

echo "=== Golden Sample Fetcher ==="
echo "Golden list: $GOLDEN_LIST_FILE"
echo "Corpus dir: $CORPUS_DIR"
echo ""

# Validate inputs
if [[ ! -f "$GOLDEN_LIST_FILE" ]]; then
    echo "Error: Golden list file not found: $GOLDEN_LIST_FILE"
    exit 1
fi

# Create corpus directory
mkdir -p "$CORPUS_DIR"

# Parse golden list and download specs
DOWNLOADED=0
FAILED=0
SKIPPED=0

# Skip header lines (start with #)
while IFS= read -r LINE; do
    # Skip comments and empty lines
    [[ "$LINE" =~ ^# ]] && continue
    [[ -z "$LINE" ]] && continue

    # Parse line: API_ID VERSION URL
    API_ID=$(echo "$LINE" | awk '{print $1}')
    VERSION=$(echo "$LINE" | awk '{print $2}')
    OPENAPI_URL=$(echo "$LINE" | awk '{print $3}')

    if [[ -z "$API_ID" || -z "$VERSION" || -z "$OPENAPI_URL" ]]; then
        echo "Warning: Skipping malformed line: $LINE"
        continue
    fi

    # Sanitize API ID for filename
    SAFE_NAME=$(echo "$API_ID" | sed 's/[^a-zA-Z0-9._-]/_/g')

    echo -ne "\rDownloading [$DOWNLOADED]: $SAFE_NAME"

    OUTPUT_FILE="$CORPUS_DIR/${SAFE_NAME}.json"

    # Skip if already exists
    if [[ -f "$OUTPUT_FILE" ]]; then
        ((SKIPPED++))
        continue
    fi

    # Download the spec
    if curl -s --fail -o "$OUTPUT_FILE" "$OPENAPI_URL"; then
        # Validate it's valid JSON
        if jq empty "$OUTPUT_FILE" 2>/dev/null; then
            ((DOWNLOADED++))
        else
            rm -f "$OUTPUT_FILE"
            ((FAILED++))
        fi
    else
        ((FAILED++))
    fi
done < "$GOLDEN_LIST_FILE"

echo ""
echo ""
echo "=== Download Summary ==="
echo "Successfully downloaded: $DOWNLOADED"
echo "Failed: $FAILED"
echo "Skipped (already exists): $SKIPPED"
echo "Total corpus files: $(find "$CORPUS_DIR" -type f -name "*.json" | wc -l)"

# Write metadata
cat > "$CORPUS_DIR/metadata.json" << EOF
{
  "fetched_date": "$(date -u +"%Y-%m-%dT%H:%M:%SZ")",
  "golden_list": "$GOLDEN_LIST_FILE",
  "downloaded": $DOWNLOADED,
  "failed": $FAILED,
  "skipped": $SKIPPED,
  "total_files": $(find "$CORPUS_DIR" -type f -name "*.json" | wc -l)
}
EOF

echo "Metadata written to: $CORPUS_DIR/metadata.json"
echo ""
echo "Golden sample ready for benchmarking!"
