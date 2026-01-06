#!/usr/bin/env bash
# Setup script for attestation trust anchors in CI/CD
#
# Usage:
#   ./scripts/setup-trust-anchors.sh [options]
#
# Options:
#   --key-file <path>     Path to PEM file to add as trusted key
#   --key-id <id>         ID for the key (default: "main")
#   --list                List all trusted keys
#   --remove <id>         Remove a trusted key by ID
#   --export <id>         Export a trusted key by ID
#   --init                Initialize trust anchors directory

set -euo pipefail

TRUSTED_DIR="${HOME}/.oas-verify/trusted-keys"
ACTION=""
KEY_FILE=""
KEY_ID=""
REMOVE_ID=""
EXPORT_ID=""

usage() {
    cat <<EOF
Usage: $0 [options]

Setup trust anchors for attestation verification.

Options:
  --key-file <path>     Path to PEM file to add as trusted key
  --key-id <id>         ID for the key (default: "main")
  --list                List all trusted keys
  --remove <id>         Remove a trusted key by ID
  --export <id>         Export a trusted key by ID
  --init                Initialize trust anchors directory
  --help                Show this help message

Examples:
  # Initialize trust anchors
  $0 --init

  # Add a trusted key
  $0 --key-file ./ci-public-key.pem --key-id ci

  # List all trusted keys
  $0 --list

  # Export a key for GitHub secret
  $0 --export main

  # Remove a key
  $0 --remove old-key
EOF
}

init_trust_dir() {
    echo "Initializing trust anchors directory at ${TRUSTED_DIR}"
    mkdir -p "${TRUSTED_DIR}"
    echo "✓ Trust anchors directory ready"
}

add_trusted_key() {
    local key_file="$1"
    local key_id="${2:-main}"

    if [ ! -f "${key_file}" ]; then
        echo "Error: Key file not found: ${key_file}" >&2
        exit 1
    fi

    # Initialize directory if needed
    mkdir -p "${TRUSTED_DIR}"

    local dest="${TRUSTED_DIR}/${key_id}.pem"

    if [ -f "${dest}" ]; then
        echo "Warning: Key '${key_id}' already exists. Overwriting..."
    fi

    cp "${key_file}" "${dest}"
    echo "✓ Added trusted key '${key_id}' from ${key_file}"

    # Verify the key
    if command -v oas-verify &> /dev/null; then
        echo "Verifying key format..."
        if oas-verify verify-attestation "${key_file}" 2>&1 | grep -q "public key"; then
            echo "✓ Key format verified"
        else
            echo "⚠️  Warning: Key format could not be verified"
        fi
    fi
}

list_trusted_keys() {
    if [ ! -d "${TRUSTED_DIR}" ]; then
        echo "No trust anchors directory found. Run '$0 --init' first."
        exit 1
    fi

    local keys=($(find "${TRUSTED_DIR}" -name "*.pem" -type f 2>/dev/null | sort))

    if [ ${#keys[@]} -eq 0 ]; then
        echo "No trusted keys found in ${TRUSTED_DIR}"
        return
    fi

    echo "Trusted keys in ${TRUSTED_DIR}:"
    echo ""

    for key in "${keys[@]}"; do
        local key_name=$(basename "${key}" .pem)
        local key_size=$(stat -f%z "${key}" 2>/dev/null || stat -c%s "${key}" 2>/dev/null)
        local fingerprint=$(openssl pkey -in "${key}" -pubout -outform DER 2>/dev/null | sha256sum | cut -d' ' -f1 || echo "unknown")

        printf "  %-20s %8d bytes  %s\n" "${key_name}" "${key_size}" "${fingerprint:0:16}..."
    done
}

remove_trusted_key() {
    local key_id="$1"
    local key_path="${TRUSTED_DIR}/${key_id}.pem"

    if [ ! -f "${key_path}" ]; then
        echo "Error: Key '${key_id}' not found" >&2
        exit 1
    fi

    rm -f "${key_path}"
    echo "✓ Removed trusted key '${key_id}'"
}

export_trusted_key() {
    local key_id="$1"
    local key_path="${TRUSTED_DIR}/${key_id}.pem"

    if [ ! -f "${key_path}" ]; then
        echo "Error: Key '${key_id}' not found" >&2
        exit 1
    fi

    cat "${key_path}"
}

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --key-file)
            KEY_FILE="$2"
            shift 2
            ;;
        --key-id)
            KEY_ID="$2"
            shift 2
            ;;
        --list)
            ACTION="list"
            shift
            ;;
        --remove)
            ACTION="remove"
            REMOVE_ID="$2"
            shift 2
            ;;
        --export)
            ACTION="export"
            EXPORT_ID="$2"
            shift 2
            ;;
        --init)
            ACTION="init"
            shift
            ;;
        --help)
            usage
            exit 0
            ;;
        *)
            echo "Error: Unknown option: $1" >&2
            usage
            exit 1
            ;;
    esac
done

# Execute action
case "${ACTION}" in
    init)
        init_trust_dir
        ;;
    list)
        list_trusted_keys
        ;;
    remove)
        if [ -z "${REMOVE_ID}" ]; then
            echo "Error: --remove requires a key ID" >&2
            exit 1
        fi
        remove_trusted_key "${REMOVE_ID}"
        ;;
    export)
        if [ -z "${EXPORT_ID}" ]; then
            echo "Error: --export requires a key ID" >&2
            exit 1
        fi
        export_trusted_key "${EXPORT_ID}"
        ;;
    "")
        if [ -n "${KEY_FILE}" ]; then
            add_trusted_key "${KEY_FILE}" "${KEY_ID:-main}"
        else
            echo "Error: No action specified" >&2
            usage
            exit 1
        fi
        ;;
esac
