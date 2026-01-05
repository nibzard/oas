#!/usr/bin/env bash
# Rule catalog linter - validates OAS rule catalog YAML files
# Usage: ./lint-rules.sh [rules.yaml]
# Exits with 1 if validation fails, 0 if all valid

set -euo pipefail

# Default to OAS 3.1 rules if no argument provided
RULES_FILE="${1:-$(dirname "$0")/oas31.rules.yaml}"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

ERRORS=0
WARNINGS=0

# Validate file exists
if [[ ! -f "$RULES_FILE" ]]; then
    echo -e "${RED}ERROR: Rules file not found: $RULES_FILE${NC}"
    exit 1
fi

echo "Linting rule catalog: $RULES_FILE"
echo "======================================"

# Parse YAML using yq if available, otherwise fallback to basic grep/awk
if command -v yq &> /dev/null; then
    LINT_WITH_YQ=1
else
    LINT_WITH_YQ=0
    echo -e "${YELLOW}WARNING: yq not found, using basic parsing (install yq for better validation)${NC}"
fi

# Validation functions

check_required_fields() {
    local required_fields=("id" "oas_version" "level" "spec_ref" "description" "status")
    local rule_num="$1"
    local rule_id="$2"

    for field in "${required_fields[@]}"; do
        if [[ $LINT_WITH_YQ -eq 1 ]]; then
            field_value=$(yq eval ".rules[$rule_num].$field" "$RULES_FILE" 2>/dev/null || echo "")
        else
            # Fallback: grep for field in rule entry
            field_value=$(grep -A 20 "^  - id: $rule_id" "$RULES_FILE" | grep "    $field:" | cut -d: -f2 | xargs || echo "")
        fi

        if [[ -z "$field_value" || "$field_value" == "null" ]]; then
            echo -e "${RED}ERROR: Rule $rule_id missing required field: $field${NC}"
            ((ERRORS++))
        fi
    done
}

check_rule_id_format() {
    local rule_id="$1"
    # Pattern: OAS{MAJOR}{MINOR}.{AREA}.{RULE_NAME}
    # Example: OAS31.STRUCT.MISSING_INFO
    if [[ ! "$rule_id" =~ ^OAS[0-9]+\.[A-Z_]+\.[A-Z_]+$ ]]; then
        echo -e "${RED}ERROR: Invalid rule ID format: $rule_id${NC}"
        echo "  Expected format: OAS{MAJOR}{MINOR}.{AREA}.{RULE_NAME}"
        echo "  Example: OAS31.STRUCT.MISSING_INFO"
        ((ERRORS++))
    fi
}

check_valid_status() {
    local rule_id="$1"
    local status="$2"
    local valid_statuses=("active" "proposed" "deprecated" "reserved")

    if [[ ! " ${valid_statuses[@]} " =~ " ${status} " ]]; then
        echo -e "${YELLOW}WARNING: Rule $rule_id has non-standard status: $status${NC}"
        echo "  Valid statuses: ${valid_statuses[*]}"
        ((WARNINGS++))
    fi
}

check_valid_level() {
    local rule_id="$1"
    local level="$2"
    local valid_levels=("MUST" "SHOULD" "MAY" "MUST NOT" "SHOULD NOT")

    if [[ ! " ${valid_levels[@]} " =~ " ${level} " ]]; then
        echo -e "${RED}ERROR: Rule $rule_id has invalid level: $level${NC}"
        echo "  Valid levels: ${valid_levels[*]}"
        ((ERRORS++))
    fi
}

# Main validation logic

if [[ $LINT_WITH_YQ -eq 1 ]]; then
    # Get total number of rules
    RULE_COUNT=$(yq eval '.rules | length' "$RULES_FILE")

    echo "Found $RULE_COUNT rules to validate..."
    echo ""

    # Track rule IDs for uniqueness check
    declare -A RULE_IDS

    for ((i=0; i<RULE_COUNT; i++)); do
        rule_id=$(yq eval ".rules[$i].id" "$RULES_FILE")
        oas_version=$(yq eval ".rules[$i].oas_version" "$RULES_FILE")
        level=$(yq eval ".rules[$i].level" "$RULES_FILE")
        status=$(yq eval ".rules[$i].status" "$RULES_FILE")

        # Check rule ID uniqueness
        if [[ -n "${RULE_IDS[$rule_id]:-}" ]]; then
            echo -e "${RED}ERROR: Duplicate rule ID: $rule_id${NC}"
            ((ERRORS++))
        fi
        RULE_IDS[$rule_id]=1

        # Validate rule ID format
        check_rule_id_format "$rule_id"

        # Check required fields
        check_required_fields "$i" "$rule_id"

        # Validate status
        check_valid_status "$rule_id" "$status"

        # Validate level
        check_valid_level "$rule_id" "$level"

        # Check OAS version format
        if [[ ! "$oas_version" =~ ^[0-9]+\.[0-9]+$ ]]; then
            echo -e "${YELLOW}WARNING: Rule $rule_id has non-standard oas_version: $oas_version${NC}"
            ((WARNINGS++))
        fi
    done
else
    # Fallback parsing without yq
    echo "Using basic YAML parsing..."
    echo ""

    declare -A RULE_IDS

    # Extract rule IDs and validate
    while IFS= read -r line; do
        if [[ "$line" =~ ^[[:space:]]*-[[:space:]]*id:[[:space:]](.+)$ ]]; then
            rule_id="${BASH_REMATCH[1]}"

            # Check uniqueness
            if [[ -n "${RULE_IDS[$rule_id]:-}" ]]; then
                echo -e "${RED}ERROR: Duplicate rule ID: $rule_id${NC}"
                ((ERRORS++))
            fi
            RULE_IDS[$rule_id]=1

            # Validate format
            check_rule_id_format "$rule_id"

            # Check required fields (basic check)
            rule_block=$(grep -A 20 "^  - id: $rule_id" "$RULES_FILE")

            for field in "oas_version" "level" "spec_ref" "description" "status"; do
                if ! echo "$rule_block" | grep -q "^    $field:"; then
                    echo -e "${RED}ERROR: Rule $rule_id missing required field: $field${NC}"
                    ((ERRORS++))
                fi
            done
        fi
    done < "$RULES_FILE"
fi

# Summary
echo ""
echo "======================================"
echo "Validation Summary:"
echo -e "  Errors:   ${RED}${ERRORS}${NC}"
echo -e "  Warnings: ${YELLOW}${WARNINGS}${NC}"

if [[ $ERRORS -gt 0 ]]; then
    echo -e "\n${RED}FAILED: Rule catalog validation failed${NC}"
    exit 1
else
    echo -e "\n${GREEN}PASSED: Rule catalog is valid${NC}"
    exit 0
fi
