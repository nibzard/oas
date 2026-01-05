#!/bin/bash
# Normalize corpus paths and exclude duplicates deterministically
# Deduplicates specs by content hash and removes redundant files

set -euo pipefail

# Default values
CORPUS_DIR="${CORPUS_DIR:-./corpus}"
METADATA_FILE="$CORPUS_DIR/metadata.json"

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --corpus-dir)
            CORPUS_DIR="$2"
            shift 2
            ;;
        --help)
            echo "Usage: $0 [OPTIONS]"
            echo "Options:"
            echo "  --corpus-dir PATH        Path to corpus directory (default: ./corpus)"
            echo "  --help                   Show this help message"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

echo "=== Corpus Normalization ==="
echo "Corpus directory: $CORPUS_DIR"
echo ""

if [[ ! -d "$CORPUS_DIR" ]]; then
    echo "Error: Corpus directory not found: $CORPUS_DIR"
    exit 1
fi

# Find all spec files
echo "Scanning for spec files..."
mapfile -t SPEC_FILES < <(find "$CORPUS_DIR" -type f \( -name "*.json" -o -name "*.yaml" -o -name "*.yml" \) -not -name "metadata.json" -not -name "duplicates.json")

TOTAL_FILES=${#SPEC_FILES[@]}
echo "Found $TOTAL_FILES spec files"

# Calculate hashes and detect duplicates
declare -A HASH_MAP
declare -a DUPLICATE_FILES
declare -a KEEP_FILES

for SPEC_FILE in "${SPEC_FILES[@]}"; do
    FILE_HASH=$(sha256sum "$SPEC_FILE" | awk '{print $1}')

    if [[ -n "${HASH_MAP[$FILE_HASH]:-}" ]]; then
        # Duplicate found
        DUPLICATE_FILES+=("$SPEC_FILE (duplicate of ${HASH_MAP[$FILE_HASH]})")
    else
        # First occurrence
        HASH_MAP[$FILE_HASH]="$SPEC_FILE"
        KEEP_FILES+=("$SPEC_FILE")
    fi
done

UNIQUE_COUNT=${#KEEP_FILES[@]}
DUPLICATE_COUNT=${#DUPLICATE_FILES[@]}

echo "Unique files: $UNIQUE_COUNT"
echo "Duplicate files: $DUPLICATE_COUNT"

# Remove duplicates
if [[ $DUPLICATE_COUNT -gt 0 ]]; then
    echo ""
    echo "Removing duplicate files..."

    for DUPLICATE_ENTRY in "${DUPLICATE_FILES[@]}"; do
        DUPLICATE_FILE=$(echo "$DUPLICATE_ENTRY" | awk '{print $1}')
        echo "  Removing: $(basename "$DUPLICATE_FILE")"
        rm -f "$DUPLICATE_FILE"
    done
fi

# Sort files by path for deterministic ordering
mapfile -t SORTED_FILES < <(printf '%s\n' "${KEEP_FILES[@]}" | sort)

# Write duplicates report
if [[ $DUPLICATE_COUNT -gt 0 ]]; then
    echo ""
    echo "Writing duplicates report..."
    cat > "$CORPUS_DIR/duplicates.json" << EOF
{
  "normalized_date": "$(date -u +"%Y-%m-%dT%H:%M:%SZ")",
  "total_files_scanned": $TOTAL_FILES,
  "unique_files": $UNIQUE_COUNT,
  "duplicate_files_removed": $DUPLICATE_COUNT,
  "duplicates": [
$(IFS=$'\n'; echo "${DUPLICATE_FILES[*]}" | sed 's/.*/    "&",/' | sed '$ s/,$//')
  ]
}
EOF
fi

# Update metadata
if [[ -f "$METADATA_FILE" ]]; then
    echo ""
    echo "Updating metadata..."
    tmp=$(mktemp)
    jq --arg date "$(date -u +"%Y-%m-%dT%H:%M:%SZ")" \
       --arg unique "$UNIQUE_COUNT" \
       --arg removed "$DUPLICATE_COUNT" \
       '.normalized_date = $date | .unique_files = ($unique | tonumber) | .duplicates_removed = ($removed | tonumber)' \
       "$METADATA_FILE" > "$tmp" && mv "$tmp" "$METADATA_FILE"
fi

echo ""
echo "=== Normalization Complete ==="
echo "Total unique files: $UNIQUE_COUNT"
echo "Duplicates removed: $DUPLICATE_COUNT"
echo ""
echo "Corpus is normalized and ready!"
