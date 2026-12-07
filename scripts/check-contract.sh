#!/usr/bin/env bash
set -euo pipefail
root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"
actual="$(mktemp)"
trap 'rm -f "$actual"' EXIT
cargo run --quiet -p orchard-core --example runtime_contract > "$actual"
node -e 'const fs=require("node:fs");const a=JSON.parse(fs.readFileSync(process.argv[1],"utf8"));const b=JSON.parse(fs.readFileSync(process.argv[2],"utf8"));if(JSON.stringify(a)!==JSON.stringify(b))process.exit(1);' contracts/runtime-shape.json "$actual"
node scripts/contract-check.cjs --self-test
echo "exact interface contract aligned: idea-orchard.v2"
