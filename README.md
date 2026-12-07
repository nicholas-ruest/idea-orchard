# Idea Orchard

**Grow genuinely different creative options instead of mistaking paraphrases for a rich idea pool.** Idea Orchard is a no-login, local-first studio for product and brand teams. Plant proposals, connect each to its evidence roots, then watch an interactive canopy reveal semantic families, shared ancestry, depleted breadth, and the lowest-cost route toward an underused source reservoir.

The app is a creative workspace—not an originality detector, governance console, or automated decision-maker. All analysis runs in Rust/WebAssembly in the browser. Nothing is uploaded.

## Product journey

1. Start from the honest no-project screen, then open the seeded Harbor Market workshop.
2. Select an idea in the canopy to see its evidence roots.
3. Follow the glowing multi-hop route across typed reservoirs, then use its target root.
4. Plant a new idea from that root and watch the effective-family count change.
5. Export an opaque, hash-bound `.orchard` snapshot; reload or import it later.

![Desktop Idea Orchard customer workflow](docs/assets/idea-orchard-desktop.png)

![Mobile Idea Orchard customer workflow](docs/assets/idea-orchard-mobile.png)

## Architecture

```mermaid
flowchart LR
  UI[Strict TypeScript\npresentation only] -->|JSON commands| WASM[orchard-wasm\nthin generated bridge]
  WASM --> CORE[orchard-core\nvalidation + state + analysis]
  CORE --> AM[Automerge\nversioned snapshots]
  CORE --> PG[petgraph\nancestry DAG]
  CORE --> RV[RuVector e-means\nsemantic families]
  CORE --> BM[ruvnet/bmssp\nrenewal route]
  CORE --> B3[BLAKE3\nreceipts]
  UI -->|opaque bytes only| LS[(browser storage)]
```

Rust owns domain models, bounds, validation, state transitions, feature hashing, clustering, ancestry discounting, Hill–Shannon diversity, routing, deterministic layout, canonical export, and receipts. TypeScript owns accessible rendering, focus/keyboard interaction, file selection, and opaque browser persistence. If WASM fails, the UI stops explicitly; there is no TypeScript semantic fallback.

## Frontier mechanism and falsification

The candidate mechanism is **ancestry-discounted semantic Hill diversity with renewal routing**:

- bounded text becomes normalized signed word/bigram feature vectors;
- seeded RuVector e-means forms semantic families;
- a family cannot count as independent breadth beyond its distinct declared source signatures;
- Hill–Shannon effective family count measures the remaining option stock;
- a trigger fires below 80% retained breadth;
- BMSSP finds a minimum-cost multi-hop path through source and typed reservoir nodes to a category the selected idea has not used.

Complexity is `O(text)` for feature hashing, `O(N × K × D × I)` for e-means, `O(V + E)` for graph validation, and worst-case `O(VE)` for the selected Bellman–Ford BMSSP implementation.

The checked `calibration-v2` run contains 12 explicit fixtures whose content, source assignments, and ancestry are stored independently from expected labels. It evaluates the declared `[0.65, 0.70, 0.75, 0.80, 0.85]` grid, freezes 0.80 by the documented best-F1/lowest-FPR/closest-to-0.80 tie rule, and records 32 dimensions, cluster cap 4, and model seed 42. The disjoint `held-out-v2` evaluation consumes that compiled constant across 24 separately named fixtures: 8 broad, 8 lexical-collapse cases with varied source IDs, and 8 lineage cases whose ancestry chain drives collapse. Both reports emit content digests, assignments, topology, ratios, predictions, and labels separately.

| Measure | Baseline: exact-title uniqueness | Candidate |
|---|---:|---:|
| Collapse F1 | 0.00 | **1.00** |
| F1 gain | — | **+1.00** |
| Broad-set false-positive rate | — | **0.00** |
| Gate | F1 ≥ 0.85; gain ≥ 0.25; FPR ≤ 0.10 | **pass** |

Run selection evidence with `cargo run -p orchard-core --example calibration_benchmark` and evaluation evidence with `cargo run -p orchard-core --example held_out_benchmark`. These authored synthetic fixtures demonstrate a bounded mechanism and do not establish performance on real creative teams.

## Runtime integrations

Every selected project has a success and rejection test in `orchard-core`.

| Project | Organization | License | Pinned revision/version | Indispensable runtime role | Capability lost without it |
|---|---|---|---|---|---|
| Automerge | automerge | MIT | 0.12.0; tag commit `1755d0dbd9a467cb849cf08a5c86e207835f5533` | persistent versioned document heads, structured decision history, restart, and deterministic replay | durable revisions, old-snapshot replay, and auditable decisions |
| petgraph | petgraph | MIT OR Apache-2.0 | 0.8.3; `162903562ce5b00cdba390a0d9c1bb80f1c75bf5` | ancestry DAG and cycle rejection | trustworthy ancestry discounting |
| BLAKE3 | BLAKE3-team | CC0-1.0 OR Apache-2.0 | 1.8.9; `3d2992d47ca48a023da9f20dd458d1dadc3ab895` | canonical project and analysis receipts | deterministic evidence identity |
| RuVector e-means | ruvnet/RuVector | MIT | 0.1.0; `9864a652719b2e922336118542a7a012477a0f22` | seeded semantic-family clustering | semantic collapse detection |
| bmssp | ruvnet/bmssp | MIT | v1.0.1; `7008b461feae307dff1b240107f38a7ed8419f6c` | minimum-cost source-renewal route | actionable replenishment path |

Success/rejection coverage includes increasing Automerge history/old snapshot replay/corrupt bytes, petgraph valid DAG/cycle, BLAKE3 stable/tampered content, RuVector deterministic fit/bad dimensions, and BMSSP reachable/unreachable/out-of-range paths.

## Build and verification

Requirements: Rust 1.90+ (the repository pins 1.99.1), Node 22+, npm 10+, `wasm-pack`, `cargo-audit`, and the `wasm32-unknown-unknown` target.

```bash
npm ci
./scripts/validate.sh
npm run dev
```

`scripts/validate.sh` first rejects a dirty worktree before creating its ignored evidence directory, records the exact HEAD, then runs Rust formatting; warning-denied all-target/all-feature Clippy; all-feature tests; release build; warning-free docs; clean workspace packaging; forbidden-unsafe scan; RustSec; calibration and held-out evidence; frozen frontend install; WASM build; strict typecheck; lint; unit tests; production build; browser journeys; production dependency audit; Schemars-derived Rust-to-TypeScript contract drift; language inventory; and SHA-256 evidence manifests.

## Language inventory

Run `./scripts/language-inventory.sh` for reproducible, computed production/test/evidence/presentation/runtime-JavaScript/tooling-JavaScript/generated/vendored/documentation counts, the actual Rust share of all first-party code, and the separately computed Rust share of domain logic. Generated wasm-bindgen JavaScript and WASM bytes are separate. There is no handwritten runtime JavaScript; the checked contract parser is tooling JavaScript. TypeScript is explicitly presentation and interaction code, while all domain logic remains Rust.

## Provenance, privacy, and security

- Inputs are classified as authored, observed, synthetic, or inferred; the seed is authored and clearly says it is not customer-validated.
- Every idea preserves identity, timestamp, source IDs, assumptions, and a content-bound receipt; every source has its own validated BLAKE3 content hash.
- Every accepted command updates the loaded Automerge document rather than rebuilding it, preserving heads and increasing change depth. Its structured decision record stores sequence, action, time, canonical command JSON, and a recomputed lowercase-hex command hash; replay from the same snapshot is deterministic and old snapshots remain readable.
- Imports are rejected before read above 1 MiB in the browser and again above the Rust snapshot bound; malformed base64, Automerge bytes, JSON, hashes, IDs, references, cycles, counts, and text bounds fail closed.
- Mutations operate on a staged clone. Rejected input never replaces the last accepted local snapshot.
- No network API, cookie, account, analytics, telemetry, or server persistence is used. The Google font request is decorative only; system fonts remain usable if blocked.
- Exported snapshots can contain user-authored creative material. Users control where those files go.

## Limits and non-claims

Feature hashing is a compact deterministic representation, not a language model. Small samples, multilingual text, sparse descriptions, weak source declarations, authored cost values, hash collisions, and seed sensitivity can distort families or routes. The app does **not** prove originality, truth, independence, representativeness, factual quality, customer demand, legal clearance, or causal diversity. A highlighted route is a prompt to seek disjoint evidence, not an instruction to adopt an idea.

## License

Idea Orchard is released under the [MIT License](LICENSE). Third-party projects retain their own licenses.
