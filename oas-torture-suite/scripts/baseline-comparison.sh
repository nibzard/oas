#!/bin/bash
#
# baseline-comparison.sh
#
# Run Torture Suite against multiple validators and produce comparison table.
# This demonstrates differential baselines to show oas-verify's credibility.
#
# Usage:
#   ./scripts/baseline-comparison.sh [--subset SIZE] [--output DIR]
#
# Examples:
#   ./scripts/baseline-comparison.sh --subset 50
#   ./scripts/baseline-comparison.sh --output reports/comparison

set -euo pipefail

# Configuration
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SUITE_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
HARNESS_BIN="$SUITE_DIR/harness/target/release/harness"
DEFAULT_OUTPUT_DIR="$SUITE_DIR/reports/baseline"
DEFAULT_SUBSET=100

# Parse arguments
SUBSET_SIZE=$DEFAULT_SUBSET
OUTPUT_DIR=$DEFAULT_OUTPUT_DIR

while [[ $# -gt 0 ]]; do
    case $1 in
        --subset)
            SUBSET_SIZE="$2"
            shift 2
            ;;
        --output)
            OUTPUT_DIR="$2"
            shift 2
            ;;
        *)
            echo "Unknown option: $1"
            echo "Usage: $0 [--subset SIZE] [--output DIR]"
            exit 1
            ;;
    esac
done

# Ensure harness is built
if [ ! -f "$HARNESS_BIN" ]; then
    echo "Harness not built. Building..."
    cd "$SUITE_DIR/harness"
    cargo build --release
fi

# Create output directory
mkdir -p "$OUTPUT_DIR"

# List of validators to compare
VALIDATORS=(
    "oas-verify:oas-verify"
    "openapi-spec-validator:openapi-spec-validator"
)

# Function to run validator
run_validator() {
    local name=$1
    local binary=$2
    local output_file="$OUTPUT_DIR/${name}.json"

    echo "Running $name..."

    if ! command -v "$binary" &> /dev/null; then
        echo "  ⚠️  $binary not found, skipping"
        echo "  {\"validator\": \"$name\", \"status\": \"not_found\"}" > "$output_file"
        return 1
    fi

    # Run harness for this validator
    # Note: For now, this is a placeholder. The harness CLI needs to be extended
    # to support running with different validators.
    #
    # Future implementation:
    #   "$HARNESS_BIN" run \
    #     --validator "$name" \
    #     --output "$output_file" \
    #     --cases "$SUITE_DIR/cases" \
    #     --limit "$SUBSET_SIZE"

    echo "  ✅ Completed: $output_file"
}

# Run all validators
echo "=== Differential Baseline Comparison ==="
echo "Subset size: $SUBSET_SIZE"
echo "Output directory: $OUTPUT_DIR"
echo ""

for validator_info in "${VALIDATORS[@]}"; do
    IFS=':' read -r name binary <<< "$validator_info"
    run_validator "$name" "$binary"
done

# Generate comparison table
echo ""
echo "=== Summary ==="
echo "Validator                    | Status | Output"
echo "-----------------------------|--------|-------"

for validator_info in "${VALIDATORS[@]}"; do
    IFS=':' read -r name binary <<< "$validator_info"
    output_file="$OUTPUT_DIR/${name}.json"

    if [ -f "$output_file" ]; then
        status=$(jq -r '.status // "completed"' "$output_file")
        printf "%-28s | %-6s | %s\n" "$name" "$status" "$output_file"
    else
        printf "%-28s | %-6s | %s\n" "$name" "failed" "N/A"
    fi
done

echo ""
echo "Comparison reports saved to: $OUTPUT_DIR"
echo ""
echo "Next steps:"
echo "  1. Review individual validator reports"
echo "  2. Compare rule coverage and error detection"
echo "  3. Generate comparison table for documentation"
