#!/bin/bash
set -x

# Clean up
rm -f /tmp/test-*.sigstore /tmp/test-*.pem /tmp/test-*.yaml

# Create test API
echo '{"openapi":"3.1.0","info":{"title":"Test","version":"1.0"},"paths":{}}' > /tmp/test-api.yaml

# Sign it
./target/debug/oas-verify verify /tmp/test-api.yaml --sign --key /tmp/test-key.pem

# Now verify
./target/debug/oas-verify verify-attestation /tmp/test-api.sigstore --key /tmp/test-key.pem
