#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"
candidate_sha="$(git rev-parse HEAD)"
dirty_state="$(git status --porcelain)"
if [[ -n "$dirty_state" ]]; then
  echo "validation requires a clean exact HEAD; dirty paths:" >&2
  printf '%s\n' "$dirty_state" >&2
  exit 1
fi
mkdir -p artifacts
exec > >(tee "artifacts/validation.log") 2>&1

echo "validation_started=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "candidate_sha=$candidate_sha"
echo "dirty_state=0"

# The exact upstream BMSSP revision is vendored without rewriting its source.
cargo fmt -p orchard-core -p orchard-wasm --check
cargo clippy -p orchard-core -p orchard-wasm --all-targets --all-features --no-deps -- -D warnings
cargo test --workspace --all-features
cargo build --workspace --all-features --release
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --exclude bmssp-rust --all-features --no-deps
# Package verification uses an isolated target because Cargo's temporary local
# registry is keyed by package name/version. Reusing target/package across
# same-version commits can otherwise verify a stale internal workspace crate.
package_target="$(mktemp -d "${TMPDIR:-/tmp}/idea-orchard-package.XXXXXX")"
CARGO_TARGET_DIR="$package_target" cargo package --workspace
if rg -n '\bunsafe\s*\{' crates --glob '*.rs'; then
  echo "forbidden unsafe block found" >&2
  exit 1
fi
cargo audit --deny warnings
cargo run -p orchard-core --example calibration_benchmark | tee artifacts/calibration-selection.json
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
shasum -a 256 artifacts/calibration-selection.json artifacts/frontier-benchmark.json artifacts/language-inventory.json > artifacts/evidence-sha256.txt
echo "validation_finished=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
