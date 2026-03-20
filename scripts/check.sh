#!/usr/bin/env bash
set -euo pipefail

echo "=== Power of Ten Self-Compliance Check ==="

echo "[1/4] Formatting..."
cargo fmt --all -- --check

echo "[2/4] Clippy (pedantic + nursery)..."
cargo clippy --all-targets --all-features -- -D warnings

echo "[3/4] Tests..."
cargo test --all

echo "[4/4] Function length audit..."
echo "  Manual: review any functions flagged by clippy::too_many_lines"

echo "=== All checks passed ==="
