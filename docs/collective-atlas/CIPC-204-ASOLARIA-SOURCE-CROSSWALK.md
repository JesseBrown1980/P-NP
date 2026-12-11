# CIPC-204 — Asolaria source crosswalk and integration boundary

Date: 2026-12-11

This note records a source-level crosswalk between the live `Algorithms-of-Asolaria` catalog and the P-NP CIPC-204 acceptance plan. It is an audit note, not a solver result.

## Source pinned

Repository: https://github.com/JesseBrown1980/Algorithms-of-Asolaria

- Default branch: `main`
- `README.md` blob: `8ce925a0a6ffcd4cb39060388afdbf448d5b15a0`
- `ASOLARIA-ALGORITHM-CATALOG-SWEEP-2026-07-15.md` blob: `dec3f2f7295d6d3a14fe93ec405424d1c6dfc275`
- `ASOLARIA-ALGORITHM-CATALOG-GAPFILL-2026-07-15.md` blob: `19e15728499ce151ea51fb55dfe37e17e4672b25`

## What the catalog verifies

The catalog explicitly identifies:

1. `brown_hilbert_child`: radix-1024 address extension and finite-word nested-address law (catalog tagged MEASURED).
2. Brown-Hilbert inject-between: deepening one radix-1024 digit creates a strictly-between addressable point; the catalog explicitly separates capacity from live materialization.
3. HyperBEHCS-60D / 1024^60: an addressing-resolution count, not a count of resident SAT witness states.
4. Content-derived 60D tuple projections and RouteSelector outputs: route/address keys, not bijective payload encodings.
5. A 3,200-byte four-channel Quant8 tuple: a distinct quantization artifact, not evidence that 3,200 is a maximum tuple count.
6. The catalog explicitly distinguishes the eight-chamber scheduler/revolver from the eight orientation views of the cube.

These distinctions are binding for CIPC-204 accounting. Address count, resident state count, encoded byte count, tuple count, and retrieval work must be reported separately.

## What is not yet source-pinned

The catalog files inspected do not specify a complete SAT-ready Brown-sphere schema consisting of all of:
- the claimed 27-coordinate Pascal-modulo-three fold;
- the nested 6/12/24/48 tetrahedral chamber membership and transitions;
- the 48 signed geometric views and their exact action on tuple payloads;
- a bijective tuple encoder and decoder;
- a SAT witness-bank adapter and retrieval algorithm.

Those structures may exist in other Asolaria working files or repositories. They are not certified by the two catalog documents above. CIPC-204 must link their exact source paths, commit/blob hashes, and tests before using them as the canonical mapping. Do not conflate the 48 local coordinate views in P-NP's Boolean DAG with 48 geometric views unless a source-level mapping proves equivalence.

## Existing P-NP integration endpoints

- `native/src/collective_boolean_dag.rs`: registered 8-variable local Boolean functions, interned reduced DAG nodes, weighted PLAY, and 48 local coordinate views. Current native source fixtures cover four authenticated components and 27 weight variations per fixture; not all 1,179 CIPC203 components.
- `native/src/relic.rs`: balanced-ternary address conversion, prefix arithmetic, and exact integer triple freeze/rebuild. Its module comment explicitly separates the mathematical model from SAT correctness.
- CIPC169: 1,179 original local components; 8,794 shared nonterminal nodes versus 30,704 separate-DAG occurrences, with mapping/registration/allocator overhead excluded. Full w48 contraction remains absent.
- CIPC203: 301,824 relative truth-cell comparisons plus 4,716 ordinary and 4,716 weighted boundary comparisons in the documented replay; native accepted fixtures are a smaller four-component subset.

## Next executable acceptance sequence

1. Pin the missing Asolaria source artifacts and tests for each geometric structure above.
2. Pin the CIPC56–59 record formats, address streams, witness outputs, and independent checkers.
3. Implement only an adapter between those existing records and the source-defined Brown-Hilbert/Brown-sphere API; no replacement encoding.
4. Test exact encode/decode round trips, injectivity on the finite corpus, duplicate detection, exact-fill and first-overflow behavior.
5. Test positive witness retrieval and independently verify every returned witness. For UNSAT, require an independently checkable proof artifact; timeout is not proof.
6. Charge preprocessing, freeze, storage, address generation, lookup, state visits, decoding, and verification separately.
7. Scale the same adapter to CIPC203 only after the earlier corpus passes; keep full native 1,179-component replay and w48 contraction as separate gates.

## Verdict

SOURCE CROSSWALK PARTIAL. Existing Brown-Hilbert address-extension laws and P-NP SAT function-bank components are source-backed. The exact geometric Brown-sphere-to-SAT bijection, resident capacity, and efficient witness retrieval have not yet been established by the source files inspected here. No new CIPC-204 experiment or P=NP conclusion is claimed.
