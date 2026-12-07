const fs = require("node:fs");
const manifest = JSON.parse(fs.readFileSync("contracts/derived-contract.json", "utf8")).interfaces;
const source = fs.readFileSync("web/src/types.ts", "utf8");

function parseInterfaces(text) {
  const parsed = {};
  const pattern = /export interface (\w+)\s*\{([\s\S]*?)\n\}/g;
  for (const match of text.matchAll(pattern)) {
    const fields = {};
    for (const raw of match[2].split("\n")) {
      const line = raw.trim();
      if (line.length === 0) continue;
      const field = /^(\w+)\??:\s*(.+);$/.exec(line);
      if (field === null) throw new Error(`unparsed field in ${match[1]}: ${line}`);
      fields[field[1]] = field[2].replace(/\s+/g, " ").trim();
    }
    parsed[match[1]] = fields;
  }
  return parsed;
}

function assertExact(text) {
  const actual = parseInterfaces(text);
  const canonical = (value) => Object.fromEntries(Object.entries(value).sort(([left], [right]) => left.localeCompare(right)).map(([key, nested]) => [key, nested !== null && typeof nested === "object" ? canonical(nested) : nested]));
  if (JSON.stringify(canonical(actual)) !== JSON.stringify(canonical(manifest))) {
    throw new Error("TypeScript interface ownership or field types drifted from Rust contract");
  }
}

assertExact(source);
if (process.argv.includes("--self-test")) {
  const changed = source.replace("contentHash: string;", "contentHash: number;");
  const misplaced = source
    .replace("  contentHash: string;\n", "")
    .replace("  assumptions: string[];", "  assumptions: string[];\n  contentHash: string;");
  for (const invalid of [changed, misplaced]) {
    let rejected = false;
    try { assertExact(invalid); } catch { rejected = true; }
    if (!rejected) throw new Error("negative contract drift self-test was not rejected");
  }
}
