#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"
mkdir -p artifacts
exec > >(tee "artifacts/validation.log") 2>&1

echo "validation_started=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "candidate_sha=$(git rev-parse HEAD)"
echo "dirty_state=$(git status --porcelain | wc -l | tr -d ' ')"

# The exact upstream BMSSP revision is vendored without rewriting its source.
cargo fmt -p orchard-core -p orchard-wasm --check
cargo clippy -p orchard-core -p orchard-wasm --all-targets --all-features --no-deps -- -D warnings
cargo test --workspace --all-features
cargo build --workspace --all-features --release
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --exclude bmssp-rust --all-features --no-deps
cargo package --workspace --allow-dirty
if rg -n '\bunsafe\s*\{' crates --glob '*.rs'; then
  echo "forbidden unsafe block found" >&2
  exit 1
fi
cargo audit --deny warnings
cargo run -p orchard-core --example held_out_benchmark | tee artifacts/frontier-benchmark.json

npm ci
npm run wasm
npm run typecheck
npm run lint
npm test
npm run build
npm run e2e
npm audit --omit=dev --audit-level=high
./scripts/check-contract.sh
./scripts/language-inventory.sh | tee artifacts/language-inventory.json

find dist -type f -print0 | sort -z | xargs -0 shasum -a 256 > artifacts/dist-sha256.txt
shasum -a 256 artifacts/frontier-benchmark.json artifacts/language-inventory.json > artifacts/evidence-sha256.txt
echo "validation_finished=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
