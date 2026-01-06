#!/bin/bash
# Integration test for SBOM generation

# Don't exit on error - we want to run all tests
set +e

OAS_VERIFY="./target/release/oas-verify"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
NC='\033[0m' # No Color

# Test counter
TESTS_PASSED=0
TESTS_FAILED=0

# Function to run a test
run_test() {
    local test_name="$1"
    local command="$2"
    local expected_output="$3"

    echo "Running: $test_name"

    if eval "$command" > /tmp/sbom_test_output.json 2>&1; then
        if [ -n "$expected_output" ]; then
            if grep -q "$expected_output" /tmp/sbom_test_output.json; then
                echo -e "${GREEN}✓ PASSED${NC}: $test_name"
                ((TESTS_PASSED++))
            else
                echo -e "${RED}✗ FAILED${NC}: $test_name (output mismatch)"
                cat /tmp/sbom_test_output.json
                ((TESTS_FAILED++))
            fi
        else
            echo -e "${GREEN}✓ PASSED${NC}: $test_name"
            ((TESTS_PASSED++))
        fi
    else
        echo -e "${RED}✗ FAILED${NC}: $test_name (command failed)"
        cat /tmp/sbom_test_output.json
        ((TESTS_FAILED++))
    fi
}

# Build oas-verify in release mode
echo "Building oas-verify..."
cargo build --release --quiet

# Test 1: Basic SBOM generation
cat > /tmp/test1.yaml <<EOF
openapi: 3.1.0
info:
  title: Test API
  version: 1.0.0
paths: {}
EOF
run_test "Basic SBOM generation" "$OAS_VERIFY sbom /tmp/test1.yaml" "spdxVersion"

# Test 2: SBOM with local refs
cat > /tmp/test2.yaml <<EOF
openapi: 3.1.0
info:
  title: Test API
  version: 1.0.0
paths:
  /users:
    get:
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                \$ref: '#/components/schemas/User'
components:
  schemas:
    User:
      type: object
EOF
run_test "SBOM with local refs" "$OAS_VERIFY sbom /tmp/test2.yaml" "User"

# Test 3: SBOM with remote refs
cat > /tmp/test3.yaml <<EOF
openapi: 3.1.0
info:
  title: Test API
  version: 1.0.0
paths:
  /users:
    get:
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                \$ref: 'https://example.com/common.yaml#/components/schemas/User'
EOF
run_test "SBOM with remote refs" "$OAS_VERIFY sbom /tmp/test3.yaml" "https://example.com/common.yaml"

# Test 4: SBOM to file
run_test "SBOM to file" "$OAS_VERIFY sbom /tmp/test1.yaml --output /tmp/sbom_output.json" ""
if [ -f /tmp/sbom_output.json ]; then
    if grep -q "spdxVersion" /tmp/sbom_output.json; then
        echo -e "${GREEN}✓ PASSED${NC}: SBOM file created with valid content"
        ((TESTS_PASSED++))
    else
        echo -e "${RED}✗ FAILED${NC}: SBOM file missing expected content"
        ((TESTS_FAILED++))
    fi
else
    echo -e "${RED}✗ FAILED${NC}: SBOM file not created"
    ((TESTS_FAILED++))
fi

# Test 5: CycloneDX format
run_test "CycloneDX format" "$OAS_VERIFY sbom /tmp/test1.yaml --format cyclonedx" "document_hash"

# Test 6: OAS version detection
cat > /tmp/test6.yaml <<EOF
openapi: 3.0.0
info:
  title: Test API
  version: 1.0.0
paths: {}
EOF
run_test "OAS 3.0 version detection" "$OAS_VERIFY sbom /tmp/test6.yaml" '"3.0"'

# Summary
echo ""
echo "=========================================="
echo "SBOM Integration Test Results"
echo "=========================================="
echo "Tests passed: $TESTS_PASSED"
echo "Tests failed: $TESTS_FAILED"
echo "Total tests: $((TESTS_PASSED + TESTS_FAILED))"

if [ $TESTS_FAILED -eq 0 ]; then
    echo -e "${GREEN}All tests passed!${NC}"
    exit 0
else
    echo -e "${RED}Some tests failed!${NC}"
    exit 1
fi
