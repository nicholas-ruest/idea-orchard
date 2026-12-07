#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"
actual="$(mktemp)"
trap 'rm -f "$actual"' EXIT
cargo run --quiet -p orchard-core --example runtime_contract > "$actual"
diff -u contracts/runtime-shape.json "$actual"
node -e '
  const fs = require("node:fs");
  const shape = JSON.parse(fs.readFileSync("contracts/runtime-shape.json", "utf8"));
  const types = fs.readFileSync("web/src/types.ts", "utf8");
  const fields = Object.entries(shape).filter(([key]) => key.endsWith("Fields")).flatMap(([, value]) => value);
  const missing = [...new Set(fields)].filter((field) => !new RegExp(`\\b${field}\\??:`).test(types));
  if (missing.length > 0) { console.error(`TypeScript contract fields missing: ${missing.join(", ")}`); process.exit(1); }
'
echo "structural contract aligned: idea-orchard.v2"
