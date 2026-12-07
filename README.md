<div align="center">

# 🌳 Idea Orchard

### Grow options, not echoes.

**A private, local-first creative studio that shows when a room full of ideas is really one idea wearing different clothes.**

[**Open the live application →**](https://nicholas-ruest.github.io/idea-orchard/) · [See the Rust core](crates/orchard-core/src) · [Read the architecture decision](docs/architecture/ADR-0001-rust-first-option-space.md)

![Idea Orchard grows evidence roots into semantic canopies and highlights a route toward missing creative territory](docs/assets/orchard-growth.svg)

</div>

## The problem it solves

Brainstorms often look diverse because the wording changes while the evidence, assumptions, and ancestry stay the same. Idea Orchard turns proposals into a living option-space:

- **Roots** are evidence sources and inspiration reservoirs.
- **Trunks** are proposals with declared ancestry and assumptions.
- **Canopies** are semantic families found by the Rust analysis engine.
- **Vines** expose shared ancestry that would otherwise inflate apparent variety.
- **The glowing route** shows the lowest-cost path toward evidence the selected idea has not used.

Plant a proposal, connect its evidence, and watch the orchard either broaden or reveal the echo.

![A collapsed set of paraphrases expands after evidence is renewed from a disjoint source family](docs/assets/diversity-recovery.svg)

## Five real runtime integrations

These are not name-drops or optional packages. Each project executes inside the delivered Rust/WASM application, has a tested rejection path, and removes a material capability if deleted.

### Foundational non-Ruvnet open source

> **Honest boundary:** the nightly build classified these three projects as its “enterprise” selections. That classification was too loose. They are real, indispensable runtime OSS, but they are not corporate projects from the NVIDIA, Microsoft, Google, Anthropic, or OpenAI class. Idea Orchard therefore does **not** satisfy that stricter corporate-enterprise requirement; this README does not pretend otherwise.

| Project | Maintainer | License | Pinned release / revision | Code that runs | What it contributes |
|---|---|---:|---|---|---|
| [Automerge](https://github.com/automerge/automerge) | Automerge | MIT | `0.12.0` · [`1755d0d`](https://github.com/automerge/automerge/commit/1755d0dbd9a467cb849cf08a5c86e207835f5533) | [`persist.rs`](crates/orchard-core/src/persist.rs#L9) | Versioned local documents, durable heads, restart, old-snapshot replay, and structured decision history |
| [petgraph](https://github.com/petgraph/petgraph) | petgraph | MIT OR Apache-2.0 | `0.8.3` · [`1629035`](https://github.com/petgraph/petgraph/commit/162903562ce5b00cdba390a0d9c1bb80f1c75bf5) | [`engine.rs`](crates/orchard-core/src/engine.rs#L3) | Ancestry DAG construction and cycle rejection so descendants cannot masquerade as independent ideas |
| [BLAKE3](https://github.com/BLAKE3-team/BLAKE3) | BLAKE3 team | CC0-1.0 OR Apache-2.0 | `1.8.9` · [`3d2992d`](https://github.com/BLAKE3-team/BLAKE3/commit/3d2992d47ca48a023da9f20dd458d1dadc3ab895) | [`persist.rs`](crates/orchard-core/src/persist.rs#L39) | Stable content identities, command hashes, tamper-evident snapshots, and analysis receipts |

### Official Ruvnet projects

| Project | License | Pinned release / revision | Code that runs | What it contributes |
|---|---:|---|---|---|
| [RuVector e-means](https://github.com/ruvnet/RuVector) | MIT | `ruvector-e-means 0.1.0` · [`9864a65`](https://github.com/ruvnet/RuVector/commit/9864a652719b2e922336118542a7a012477a0f22) | [`engine.rs`](crates/orchard-core/src/engine.rs#L313) | Seeded clustering of bounded semantic vectors into visible idea families |
| [BMSSP](https://github.com/ruvnet/bmssp) | MIT | `v1.0.1` · [`7008b46`](https://github.com/ruvnet/bmssp/commit/7008b461feae307dff1b240107f38a7ed8419f6c) | [`engine.rs`](crates/orchard-core/src/engine.rs#L551) | Minimum-cost multi-hop route from the selected family to an unused evidence reservoir |

![Live data moving through the five external Rust runtime integrations](docs/assets/runtime-integrations.svg)

### What disappears if an integration is removed

| Remove | Product capability lost | Exercised rejection path |
|---|---|---|
| Automerge | revisions, restart, old-snapshot replay | corrupt Automerge bytes preserve the last accepted state |
| petgraph | trustworthy ancestry discounting | cycles and dangling identities are rejected |
| BLAKE3 | deterministic evidence identity | modified payload/receipt pairs fail closed |
| RuVector e-means | semantic collapse detection | bad dimensions and non-finite vectors are rejected |
| BMSSP | actionable renewal routes | unreachable and out-of-range paths abstain safely |

## Product journey

1. Open an empty local workspace or load the seeded Harbor Market workshop.
2. Select a proposal in the canopy and trace its evidence roots.
3. Inspect effective family count—not just raw card count.
4. Follow the highlighted renewal path toward an unused source reservoir.
5. Plant a proposal from that source and watch the canopy broaden.
6. Export a hash-bound `.orchard` snapshot and restore it later.

<table>
  <tr>
    <td><img src="docs/assets/idea-orchard-desktop.png" alt="Idea Orchard desktop workflow with roots, trunks, canopies, and renewal route"></td>
    <td width="34%"><img src="docs/assets/idea-orchard-mobile.png" alt="Idea Orchard responsive mobile workflow"></td>
  </tr>
</table>

## Rust owns the meaning

All domain behavior runs in Rust compiled to WebAssembly: validation, limits, state transitions, semantic feature hashing, e-means clustering, ancestry discounting, Hill–Shannon diversity, routing, deterministic layout, persistence, canonical export, and receipts.

Strict TypeScript owns rendering, accessibility, keyboard/pointer interaction, file selection, and opaque browser storage. If WASM fails, the application stops explicitly—there is no TypeScript fallback that quietly changes the result.

![The local-first command and evidence loop from user interaction through Rust WASM to durable receipt](docs/assets/local-first-loop.svg)

```text
interaction
    │ strict typed command
    ▼
Rust/WASM ── validate ── stage mutation ── analyze ── receipt
    │              │                           │
    │              └── reject → keep last accepted snapshot
    ▼
Automerge bytes in local browser storage — never uploaded
```

## Frontier mechanism, honestly tested

Idea Orchard implements **ancestry-discounted semantic Hill diversity with renewal routing**:

1. Bounded text becomes normalized signed word/bigram feature vectors.
2. Seeded RuVector e-means forms semantic families.
3. Shared declared ancestry discounts descendants that would inflate breadth.
4. Hill–Shannon diversity reports the effective—not cosmetic—family count.
5. Below the calibrated 80% retained-breadth threshold, BMSSP finds a minimum-cost path to an unused evidence category.

Selection and evaluation are disjoint. Twelve calibration fixtures freeze the threshold; 24 separately seeded held-out fixtures test 8 genuinely broad sets, 8 lexical-collapse sets, and 8 shared-ancestry collapses.

| Held-out result | Exact-title baseline | Orchard mechanism | Required gate |
|---|---:|---:|---:|
| Collapse F1 | 0.00 | **1.00** | ≥ 0.85 |
| F1 improvement | — | **+1.00** | ≥ 0.25 |
| False positives on broad sets | — | **0.00** | ≤ 0.10 |

This synthetic benchmark demonstrates the bounded mechanism. It does **not** prove originality, creativity, market demand, factual quality, or performance on real teams.

## Run it locally

Requirements: Rust 1.90+ (the repository pins 1.99.1), Node 22+, npm 10+, `wasm-pack`, `cargo-audit`, and `wasm32-unknown-unknown`.

```bash
git clone https://github.com/nicholas-ruest/idea-orchard.git
cd idea-orchard
npm ci
./scripts/validate.sh
npm run dev
```

The one validation command runs formatting, warning-denied Clippy, 22 Rust tests, release/docs/package/unsafe/RustSec gates, disjoint frontier benchmarks, frozen frontend install, WASM and production builds, strict types/lint/unit tests, 18 desktop/mobile browser journeys, dependency audit, Rust-derived contract drift, language inventory, and SHA-256 evidence manifests.

## Privacy and failure boundaries

- No account, server, cookies, analytics, telemetry, or upload API.
- Snapshots remain opaque Automerge bytes in browser storage.
- Imports are bounded before read and revalidated inside Rust.
- Mutations run against a staged clone; rejected input cannot replace accepted state.
- Every proposal preserves source IDs, timestamp, evidence class, assumptions, and content identity.
- Exported files may contain private creative material; users control where they go.

## Limits

Feature hashing is a compact deterministic representation, not a language model. Sparse or multilingual text, weak source declarations, authored route costs, small samples, seed sensitivity, and hash collisions can distort families and routes. A highlighted route is a prompt to seek disjoint evidence—not an instruction to adopt an idea.

## Evidence and documentation

- [Architecture decision](docs/architecture/ADR-0001-rust-first-option-space.md)
- [Enterprise and Ruvnet candidate screen](docs/research/candidate-screen.md)
- [Exact-SHA validation run](https://github.com/nicholas-ruest/idea-orchard/actions/runs/47743574735)
- [Exact-SHA deployment run](https://github.com/nicholas-ruest/idea-orchard/actions/runs/47744111825)
- Reproducible language inventory: `./scripts/language-inventory.sh`

## License

Idea Orchard is released under the [MIT License](LICENSE). Every dependency retains its own license.
