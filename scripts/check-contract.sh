#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
rust_version="$(sed -n 's/.*CONTRACT_VERSION: &str = "\([^"]*\)".*/\1/p' "$root_dir/crates/orchard-core/src/lib.rs")"
ts_version="$(sed -n 's/.*CONTRACT_VERSION = "\([^"]*\)".*/\1/p' "$root_dir/web/src/types.ts")"

if [[ -z "$rust_version" || "$rust_version" != "$ts_version" ]]; then
  echo "contract drift: Rust='$rust_version' TypeScript='$ts_version'" >&2
  exit 1
fi
echo "contract aligned: $rust_version"
