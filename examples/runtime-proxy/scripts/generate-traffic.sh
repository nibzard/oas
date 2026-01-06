#!/bin/sh
set -e

echo "Starting traffic generation..."

TARGET_URL="${TARGET_URL:-http://oas-verify-proxy:8080}"
SPEC_PATH="${SPEC_PATH:-/spec/openapi.yaml}"
DURATION="${DURATION:-60}"
RPS="${RPS:-10}"

echo "Target URL: $TARGET_URL"
echo "Spec: $SPEC_PATH"
echo "Duration: ${DURATION}s"
echo "Target RPS: $RPS"

# Wait for proxy to be ready
echo "Waiting for proxy..."
sleep 5

# Generate traffic
echo "Generating traffic..."
END_TIME=$(($(date +%s) + DURATION))

while [ $(date +%s) -lt $END_TIME ]; do
    # GET /users
    curl -s -X GET "$TARGET_URL/users?limit=10" > /dev/null 2>&1 || true

    # GET /users/{id}
    USER_ID=$((RANDOM % 100))
    curl -s -X GET "$TARGET_URL/users/$USER_ID" > /dev/null 2>&1 || true

    # GET /products
    curl -s -X GET "$TARGET_URL/products" > /dev/null 2>&1 || true

    # POST /users (with deprecated field)
    curl -s -X POST "$TARGET_URL/users" \
        -H "Content-Type: application/json" \
        -d '{"name":"Test User","email":"test@example.com","legacy_id":"OLD-123"}' \
        > /dev/null 2>&1 || true

    # Sleep to maintain target RPS
    sleep "$(echo "scale=3; 1 / $RPS" | bc)"
done

echo "Traffic generation complete!"
