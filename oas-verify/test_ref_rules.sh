#!/bin/bash
set -e

echo "Testing reference rules..."

echo "1. Testing REF.MISSING_REF_FIELD..."
cargo test test_ref_missing_ref_field --lib -- --nocapture

echo "2. Testing valid ref only..."
cargo test test_valid_ref_only --lib -- --nocapture

echo "3. Testing REF.LOCAL_NOT_FOUND..."
cargo test test_ref_local_not_found --lib -- --nocapture

echo "4. Testing valid local ref..."
cargo test test_valid_local_ref --lib -- --nocapture

echo "5. Testing REF.CYCLE_DETECTED..."
cargo test test_ref_cycle_detected --lib -- --nocapture

echo "6. Testing valid self-referencing schema..."
cargo test test_valid_self_referencing_schema --lib -- --nocapture

echo "7. Testing valid all local refs..."
cargo test test_valid_all_local_refs --lib -- --nocapture

echo "All reference rule tests passed!"
