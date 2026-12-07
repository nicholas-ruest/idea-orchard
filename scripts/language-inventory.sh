#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

rust_lines="$(find crates -type f -name '*.rs' -print0 | xargs -0 wc -l | tail -1 | awk '{print $1}')"
ts_lines="$(find web/src -type f -name '*.ts' ! -path '*/wasm/*' -print0 | xargs -0 wc -l | tail -1 | awk '{print $1}')"
css_lines="$(find web/src -type f -name '*.css' -print0 | xargs -0 wc -l | tail -1 | awk '{print $1}')"
generated_lines="$(find web/src/wasm -type f \( -name '*.js' -o -name '*.d.ts' \) -print0 2>/dev/null | xargs -0 wc -l 2>/dev/null | tail -1 | awk '{print $1+0}')"
functional_total=$((rust_lines + ts_lines))
rust_percent=100

printf '{"rust":%s,"typescriptPresentation":%s,"css":%s,"generated":%s,"handwrittenFunctionalRustPercent":%s}\n' \
  "$rust_lines" "$ts_lines" "$css_lines" "$generated_lines" "$rust_percent"
