#!/usr/bin/env bash
# Test case linter - validates torture suite test case directories
# Usage: ./lint-cases.sh [cases_dir]
# Exits with 1 if validation fails, 0 if all valid

set -euo pipefail

# Default to cases directory if no argument provided
CASES_DIR="${1:-$(dirname "$0")}"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

ERRORS=0
WARNINGS=0
CASES_CHECKED=0
CASES_VALID=0

# Validate directory exists
if [[ ! -d "$CASES_DIR" ]]; then
    echo -e "${RED}ERROR: Cases directory not found: $CASES_DIR${NC}"
    exit 1
fi

echo "Linting test cases in: $CASES_DIR"
echo "======================================"
echo ""

# Required files for each test case
REQUIRED_FILES=("openapi.yaml" "expect.json" "rationale.md" "tags.json")

# Determine if CASES_DIR is a single test case or a directory of cases
# A single test case has at least one required file
is_single_case=false
for file in "${REQUIRED_FILES[@]}"; do
    if [[ -f "$CASES_DIR/$file" ]]; then
        is_single_case=true
        break
    fi
done

validate_case() {
    local case_dir="$1"
    CASES_CHECKED=$((CASES_CHECKED + 1))
    case_name="${case_dir#$CASES_DIR/}"
    case_valid=true

    echo "Checking: $case_name"

    # Check for required files
    missing_files=()
    for file in "${REQUIRED_FILES[@]}"; do
        file_path="$case_dir/$file"
        if [[ ! -f "$file_path" ]]; then
            missing_files+=("$file")
            case_valid=false
        fi
    done

    # Report missing files
    if [[ "$case_valid" == false ]]; then
        echo -e "  ${RED}✗ MISSING FILES:${NC}"
        for file in "${missing_files[@]}"; do
            echo -e "    ${RED}- $file${NC}"
        done
        ERRORS=$((ERRORS + 1))
    else
        echo -e "  ${GREEN}✓ All required files present${NC}"
        CASES_VALID=$((CASES_VALID + 1))

        # Optional: validate expect.json against schema
        expect_file="$case_dir/expect.json"
        schema_file="$(dirname "$0")/../expect.schema.json"

        if [[ -f "$schema_file" ]]; then
            if command -v ajv &> /dev/null; then
                if ! ajv validate -s "$schema_file" -d "$expect_file" --all-errors 2>/dev/null; then
                    echo -e "  ${YELLOW}⚠ expect.json does not conform to schema${NC}"
                    WARNINGS=$((WARNINGS + 1))
                fi
            elif command -v jq &> /dev/null; then
                # Basic JSON syntax check
                if ! jq empty "$expect_file" 2>/dev/null; then
                    echo -e "  ${RED}✗ expect.json has invalid JSON syntax${NC}"
                    ERRORS=$((ERRORS + 1))
                fi
            fi
        fi

        # Check tags.json has required fields
        tags_file="$case_dir/tags.json"
        if command -v jq &> /dev/null; then
            if ! jq -e '.rules and .oas_version and .category' "$tags_file" >/dev/null 2>&1; then
                echo -e "  ${YELLOW}⚠ tags.json missing required fields (rules, oas_version, category)${NC}"
                WARNINGS=$((WARNINGS + 1))
            fi
        fi
    fi

    echo ""
}

if [[ "$is_single_case" == true ]]; then
    # Validate the single case directory passed
    validate_case "$CASES_DIR"
else
    # Find all case subdirectories (exclude the lint script itself)
    # Test cases are at depth 1: cases/01-structure/case-name/
    # Or can be passed directly: cases/test-update-expect/
    while IFS= read -r -d '' case_dir; do
        # Skip the cases root dir itself
        [[ "$case_dir" == "$CASES_DIR" ]] && continue
        # Skip the lint script dir if in cases/
        [[ "$case_dir" == "$(dirname "$0")" ]] && continue
        # Skip empty category directories
        [[ -z "$(ls -A "$case_dir" 2>/dev/null)" ]] && continue

        validate_case "$case_dir"
    done < <(find "$CASES_DIR" -mindepth 1 -maxdepth 2 -type d -print0)
fi

# Summary
echo "======================================"
echo "Validation Summary:"
echo "  Cases checked: $CASES_CHECKED"
echo -e "  Cases valid:  ${GREEN}${CASES_VALID}${NC}"
echo -e "  Errors:       ${RED}${ERRORS}${NC}"
echo -e "  Warnings:     ${YELLOW}${WARNINGS}${NC}"

if [[ $ERRORS -gt 0 ]]; then
    echo -e "\n${RED}FAILED: Test case validation failed${NC}"
    exit 1
else
    echo -e "\n${GREEN}PASSED: All test cases are valid${NC}"
    exit 0
fi
