#!/bin/bash
# Corpus benchmark script for oas-verify
# Runs validation across a sample of real-world OpenAPI specs
# and aggregates outcomes by error code.

set -euo pipefail

# Default values
OAS_VERIFY_BIN="${OAS_VERIFY_BIN:-./target/release/oas-verify}"
CORPUS_DIR="${CORPUS_DIR:-./corpus}"
SAMPLE_SIZE="${SAMPLE_SIZE:-100}"
OUTPUT_FILE="${OUTPUT_FILE:-reports/nightly/corpus.json}"

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --oas-verify-bin)
            OAS_VERIFY_BIN="$2"
            shift 2
            ;;
        --corpus-dir)
            CORPUS_DIR="$2"
            shift 2
            ;;
        --sample-size)
            SAMPLE_SIZE="$2"
            shift 2
            ;;
        --output)
            OUTPUT_FILE="$2"
            shift 2
            ;;
        --help)
            echo "Usage: $0 [OPTIONS]"
            echo "Options:"
            echo "  --oas-verify-bin PATH    Path to oas-verify binary (default: ./target/release/oas-verify)"
            echo "  --corpus-dir PATH        Path to corpus directory (default: ./corpus)"
            echo "  --sample-size N          Number of specs to validate (default: 100)"
            echo "  --output PATH            Output JSON file (default: reports/nightly/corpus.json)"
            echo "  --help                   Show this help message"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

# Validate inputs
if [[ ! -f "$OAS_VERIFY_BIN" ]]; then
    echo "Error: oas-verify binary not found at: $OAS_VERIFY_BIN"
    exit 1
fi

if [[ ! -d "$CORPUS_DIR" ]]; then
    echo "Error: corpus directory not found: $CORPUS_DIR"
    echo "Please run scripts/fetch-corpus-samples.sh first to download corpus samples."
    exit 1
fi

# Create output directory
mkdir -p "$(dirname "$OUTPUT_FILE")"

# Find all OpenAPI files in corpus
echo "Discovering OpenAPI files in $CORPUS_DIR..."
mapfile -t SPEC_FILES < <(find "$CORPUS_DIR" -type f \( -name "*.json" -o -name "*.yaml" -o -name "*.yml" \) | head -n "$SAMPLE_SIZE")

TOTAL_SPECS=${#SPEC_FILES[@]}
if [[ $TOTAL_SPECS -eq 0 ]]; then
    echo "Error: No OpenAPI files found in corpus directory"
    exit 1
fi

echo "Found $TOTAL_SPECS specs to validate"

# Initialize counters
declare -A ERROR_CODE_COUNTS
declare -A ERROR_CODE_MESSAGES
TOTAL_VALID=0
TOTAL_INVALID=0
TOTAL_ERRORS=0

# Process each spec
echo "Running validations..."
CURRENT=0
for SPEC_FILE in "${SPEC_FILES[@]}"; do
    ((CURRENT++))
    echo -ne "\rProcessing [$CURRENT/$TOTAL_SPECS]: $(basename "$SPEC_FILE")"

    # Run oas-verify and capture output
    if OUTPUT="$("$OAS_VERIFY_BIN" verify --output json "$SPEC_FILE" 2>&1)"; then
        ((TOTAL_VALID++))
    else
        ((TOTAL_INVALID++))

        # Parse error codes from JSON output
        while IFS= read -r line; do
            ERROR_CODE=$(echo "$line" | jq -r '.code // empty' 2>/dev/null || true)
            if [[ -n "$ERROR_CODE" ]]; then
                ((ERROR_CODE_COUNTS[$ERROR_CODE]++))
                # Store first occurrence of error message
                if [[ -z "${ERROR_CODE_MESSAGES[$ERROR_CODE]:-}" ]]; then
                    ERROR_CODE_MESSAGES[$ERROR_CODE]=$(echo "$line" | jq -r '.message // empty' 2>/dev/null || echo "")
                fi
            fi
            ((TOTAL_ERRORS++))
        done < <(echo "$OUTPUT" | jq -c '.issues[]? // empty' 2>/dev/null || echo "")
    fi
done

echo ""
echo "Validation complete"

# Build error codes array
ERROR_CODES_JSON=""
for CODE in "${!ERROR_CODE_COUNTS[@]}"; do
    COUNT=${ERROR_CODE_COUNTS[$CODE]}
    MESSAGE="${ERROR_CODE_MESSAGES[$CODE]}"

    if [[ -n "$ERROR_CODES_JSON" ]]; then
        ERROR_CODES_JSON="$ERROR_CODES_JSON,"
    fi

    ERROR_CODES_JSON="$ERROR_CODES_JSON{\"code\":\"$CODE\",\"count\":$COUNT,\"message\":\"$(echo "$MESSAGE" | sed 's/"/\\"/g')\"}"
done

# Generate output JSON
cat > "$OUTPUT_FILE" << EOF
{
  "run_date": "$(date -u +"%Y-%m-%dT%H:%M:%SZ")",
  "corpus_dir": "$CORPUS_DIR",
  "sample_size": $SAMPLE_SIZE,
  "total_specs": $TOTAL_SPECS,
  "valid_specs": $TOTAL_VALID,
  "invalid_specs": $TOTAL_INVALID,
  "total_errors": $TOTAL_ERRORS,
  "error_codes": [$ERROR_CODES_JSON]
}
EOF

echo "Corpus benchmark results written to: $OUTPUT_FILE"

# Print summary
echo ""
echo "=== Corpus Benchmark Summary ==="
echo "Total specs validated: $TOTAL_SPECS"
echo "Valid specs: $TOTAL_VALID"
echo "Invalid specs: $TOTAL_INVALID"
echo "Total errors found: $TOTAL_ERRORS"
echo ""
echo "Top 10 error codes:"
echo "$ERROR_CODES_JSON" | jq -r 'sort_by(.count) | reverse | .[0:10] | .[] | "  \(.code): \(.count) occurrences - \(.message)"' 2>/dev/null || echo "  No errors found"
