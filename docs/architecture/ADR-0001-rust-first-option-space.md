# ADR-0001: Rust-first option-space engine

- Status: Accepted
- Date: 2026-12-06

## Context

Creative teams can produce many lexically distinct proposals that descend from the same source, transcript, or parent idea. Counting cards rewards paraphrase. Idea Orchard needs a browser product that exposes this collapse while keeping private workshop material local and recoverable.

## Decision

Use one Rust domain crate compiled both natively and to WebAssembly. Strict TypeScript renders opaque Rust results and transports opaque snapshot bytes. Rust owns all models, input bounds, state transitions, graph semantics, feature construction, clustering, diversity, route selection, export, and receipts.

The stable interface is JSON over four WASM calls: `seed_bundle`, `restore_bundle`, `analyze_project`, and `mutate_snapshot`. Every response declares `idea-orchard.v2`. `JsonSchema` derives live on the actual exported Rust models; a checked Schemars-derived contract plus exact TypeScript ownership/type parser detects drift. Rust and negative parser regressions bind `Source.contentHash` specifically.

## Invariants

1. Identity is unique, bounded, lowercase ASCII with digits/hyphens.
2. Every idea has 1–8 existing evidence roots and explicit evidence classification.
3. Ancestry is a bounded DAG; dangling, reflexive, duplicate, and cyclic links are rejected.
4. A mutation is validated and analyzed on a staged clone before durable bytes change.
5. Canonical ordering and BLAKE3 bind accepted content and measured outcome.
6. WASM failure is visible and never activates a TypeScript semantic fallback.
7. Authored, observed, synthetic, and inferred material remain distinct.
8. Every accepted command appends an ordered, content-hashed decision record; every source hash is recomputed during validation.
9. Renewal routing crosses explicit source and typed reservoir nodes; unknown reservoir categories fail closed.

## Provenance and persistence

Automerge holds canonical project JSON, its BLAKE3 receipt, and a structured list of decision maps. Each accepted mutation loads and updates the existing document, preserving heads and increasing change depth rather than recreating an envelope. Browser storage never interprets those bytes. Source identity, category, URL, observed timestamp, authored renewal cost, source hash, idea timestamp, assumptions, evidence kind, and ordered command history survive export/import and restart. Native tests prove deterministic replay, old-snapshot replay, increasing revisions, and structured history. The product does not claim or expose collaborative branch merging.

## Frontier research

The mechanism narrows the plurality-renewal hypothesis from the 2026-12-06 Frontier Research Scout: lexical growth may coexist with semantic contraction, so option stock must discount shared ancestry and replenish from disjoint reservoirs. We implement a falsifiable bounded approximation, not a universal diversity measure.

## Privacy and security

There is no backend. Browser and Rust independently bound imports; Rust revalidates every reference and finite vector. No external effects follow analysis. Content remains on-device unless the user exports it. Font delivery is the only optional external request and carries no project content.

## Alternatives

- TypeScript-only domain logic was rejected because it would violate the Rust ownership contract and invite rule drift.
- A server database was rejected because the product does not need accounts or collaboration to demonstrate its core customer outcome.
- Embedding APIs were rejected for privacy, cost, nondeterminism, and outage risk.
- Title uniqueness was retained only as the preregistered baseline because it cannot detect paraphrase or shared ancestry.
- Permanent maximum diversity was rejected: convergence after evidence and accountable choice can be correct.

## Acceptance criteria

- Local and exact-SHA CI run the fixed validation script without skips.
- Held-out collapse F1 is at least 0.85, improves at least 0.25 over baseline, and broad-set FPR is at most 0.10.
- Production browser journeys cover loading, happy path, rejected input preserving state, restart restore, keyboard/focus, semantics, contrast, reduced motion, and mobile overflow/interaction.

## Non-claims

The engine does not establish originality, truth, market demand, representativeness, legal clearance, factual quality, or causal independence. Semantic similarity and source ancestry are exploration aids only.

## Consequences

The WASM payload is larger than a presentation-only bundle and Automerge requires Rust 1.90+. In exchange, browser and native tests execute the same rules, offline state is versioned, rejection is fail-closed, and the customer can reproduce a receipt without a service account.
