#!/usr/bin/env bash
set -euo pipefail

root_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root_dir"

count_lines() {
  local total=0 file lines
  while IFS= read -r -d '' file; do
    lines="$(wc -l < "$file" | tr -d ' ')"
    total=$((total + lines))
  done
  printf '%s' "$total"
}

rust_prod="$(find crates -path '*/src/*.rs' ! -name 'tests.rs' -print0 | count_lines)"
rust_tests="$(find crates -type f \( -name 'tests.rs' -o -path '*/tests/*.rs' \) -print0 | count_lines)"
rust_evidence="$(find crates -path '*/examples/*.rs' -print0 | count_lines)"
ts_prod="$(find web/src -type f -name '*.ts' ! -name '*.test.ts' ! -path '*/wasm/*' -print0 | count_lines)"
ts_tests="$(find web/src e2e -type f \( -name '*.test.ts' -o -name '*.spec.ts' \) -print0 | count_lines)"
css="$(find web/src -type f -name '*.css' -print0 | count_lines)"
js_runtime="$(find web/src -type f -name '*.js' ! -path '*/wasm/*' -print0 | count_lines)"
js_tooling="$(find scripts -type f \( -name '*.js' -o -name '*.cjs' -o -name '*.mjs' \) -print0 | count_lines)"
generated="$(find web/src/wasm -type f \( -name '*.js' -o -name '*.d.ts' \) -print0 2>/dev/null | count_lines)"
vendored="$(find vendor -type f \( -name '*.rs' -o -name '*.toml' -o -name '*.md' \) -print0 | count_lines)"
docs="$(find . -type f -name '*.md' ! -path './vendor/*' ! -path './node_modules/*' ! -path './target/*' -print0 | count_lines)"
generated_wasm_bytes="$(find web/src/wasm -type f -name '*.wasm' -exec wc -c {} + 2>/dev/null | awk 'END {print $1+0}')"

functional_total=$((rust_prod + ts_prod + js_runtime + js_tooling))
rust_share="$(awk -v rust="$rust_prod" -v total="$functional_total" 'BEGIN { if (total == 0) print "0.00"; else printf "%.2f", rust * 100 / total }')"
domain_total=$((rust_prod + js_runtime))
domain_rust_share="$(awk -v rust="$rust_prod" -v total="$domain_total" 'BEGIN { if (total == 0) print "0.00"; else printf "%.2f", rust * 100 / total }')"

printf '{"rustProduction":%s,"rustTests":%s,"rustEvidence":%s,"typescriptPresentation":%s,"typescriptTests":%s,"css":%s,"javascriptRuntime":%s,"javascriptTooling":%s,"generatedBindings":%s,"generatedWasmBytes":%s,"vendored":%s,"documentation":%s,"rustShareOfAllFirstPartyCodePercent":%s,"rustShareOfDomainLogicPercent":%s}\n' \
  "$rust_prod" "$rust_tests" "$rust_evidence" "$ts_prod" "$ts_tests" "$css" "$js_runtime" "$js_tooling" "$generated" "$generated_wasm_bytes" "$vendored" "$docs" "$rust_share" "$domain_rust_share"
