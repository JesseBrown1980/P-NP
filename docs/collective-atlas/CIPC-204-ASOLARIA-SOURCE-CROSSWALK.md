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


## 2026-12-11 correction — existing Brown sphere sources located

The earlier “What is not yet source-pinned” section is superseded for the geometric/Pascal components below. A recursive source-tree audit located the relevant records already in P-NP and Asolaria. The project has these components; CIPC-204 is an integration and acceptance task, not a sphere redesign.

Pinned identities:
- P-NP tree: `df8c8040d0fb9bd3ddfc5bd629861c371fad8622`
- Asolaria tree: `1c03dca255cd374ff7e6db19790c2317c1eb2c85`
- [Absolute tuple and Omniroom codebook](https://github.com/JesseBrown1980/P-NP/blob/main/docs/collective-atlas/ABSOLUTE-TUPLE-AND-OMNIROOM-CODEBOOK-20261211.md), blob `47e1a194ac1b4e69d271de755d59443212f1eb72`
- [Tuple-room source registry](https://github.com/JesseBrown1980/P-NP/blob/main/docs/collective-atlas/TUPLE-ROOM-SOURCE-REGISTRY-20261211.hbp), blob `731225a56224c5c789119de0593cf5612d258b39`
- [CIPC145 Pascal signed views](https://github.com/JesseBrown1980/P-NP/blob/main/docs/collective-atlas/CIPC145-PASCAL-SIGNED-VIEWS.md), blob `f321f231dc022c36f2c8d80b5eca83b67e007628`
- [CIPC146 historical Pascal chambers](https://github.com/JesseBrown1980/P-NP/blob/main/docs/collective-atlas/CIPC146-HISTORICAL-PASCAL-CHAMBERS.md), blob `07d0a59c048d4ebc24a8858081333e8df4e317b1`
- [Native CIPC147 Pascal/chamber diagnostic](https://github.com/JesseBrown1980/P-NP/blob/main/native/src/cipc147_pascal.rs), blob `b0a7b038e9960fa1167e98f435b42b5b431f9c6f`
- Asolaria source records: [RIME law 0UnM](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/laws/RIME-27-LAWS-operator-original-2026-07-23/0UnM.md), [STZ9](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/laws/RIME-27-LAWS-operator-original-2026-07-23/STZ9.md), [The Radiated Slice](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/THE-RADIATED-SLICE.md), and [Addressably Addressing](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/ADDRESSABLY-ADDRESSING.md).

### What those files establish

- CIPC145 specifies the 48 signed coordinate views as six permutations × eight sign masks (B3 action), with explicit view registration. Its own record warns that the 24-view subset is not a subgroup.
- CIPC146 records the 6/12/24/48 inward tetrahedral chamber construction and a canonical representative.
- CIPC147 is committed Rust test source. It folds trinomial/multinomial exponent counts into 27 modulo-three coordinates, compares the closed formula with a 27-state integer recurrence for lengths 3, 6, 9, 12, 24, 48 and three weight choices across 48 views, and asserts 23,328 registered comparisons. It also constructs the 48 chamber orbit and asserts 2,304 action/membership checks and the determinant-volume sum. **This audit inspected the Rust source but did not execute its tests; source assertions are not a fresh runtime PASS.**
- Asolaria's RIME source records the shared/free center and 27-jection; Addressably Addressing records Brown-Hilbert address extension and inject-between. Address capacity remains distinct from materialized SAT witness storage.
- The absolute-tuple codebook distinguishes the historical “3,200 tuples” phrase from 3,200-byte Quant8/Q-PRISM/transcode artifacts. The original RIME tuple roster, serialization grammar, exact stimulus binding, and one-room maximum remain unresolved. Do not infer them from byte counts.
- P-NP's 48 local Boolean-DAG views are not automatically the same as the 48 geometric views. The adapter must explicitly preserve and map view ID, orientation/sign, channel, registration, center metadata, and decoder semantics.

### Corrected next step

Pin these existing source hashes in the CIPC-204 run manifest, then connect CIPC56–59's existing authenticated SAT records to the existing tuple/address/freeze-and-play path. Test encode/decode identity, duplicate and collision behavior, exact fill and first overflow, tamper rejection, positive witness retrieval, independently checkable UNSAT evidence, and all cold/amortized costs. Only after that baseline passes should the unchanged adapter be applied to CIPC203. Do not rebuild the sphere or substitute a new coordinate scheme.

**Corrected verdict:** Brown sphere/Pascal/chamber/address structures are source-identified and already implemented in the project. CIPC-204 SAT integration, usable resident capacity, collision/overflow acceptance, and end-to-end witness retrieval remain unverified. This correction claims no new Rust test run, SAT integration run, finite-domain acceptance, or standard P=NP result.

## 2026-12-11 native replay update

The exact CIPC-204 adapter is now present in `native/src/cipc204_brown_triple.rs` and its committed fixture is replayable under the native Rust crate. The focused replay reports 27 records, 24 raw points, 8 C3 orbits, 81 channel round-trips and 270 tamper controls. The full local native suite passes 173/173 tests and strict Clippy passes after the repository adds LF checkout rules for byte-authenticated fixtures.

This updates only the native adapter/replay status. Resident capacity, exact-fill/first-overflow, end-to-end CIPC56–59 witness retrieval, full CIPC145/CIPC147 mapping, and CIPC203 scale-up remain open.


## 2026-12-11 CIPC203 registration-payload audit — source replay still blocked

Recovered `CIPC203-original-color-network-replay.zip` from the Library and verified its archive SHA-256:

`3f7596072bbd1a08951fd4bfca9bd2b492827001a3e55fff1e63236eb250ca01`.

The archive contains `color_network.py`, `cipc169.py`, `cipc170-results.json`, `results.json`, `run.log`, and `SHA256SUMS`. It does **not** contain the source input `original-w28-production.zip`. The embedded `cipc169.py` requires that exact file and pins its SHA-256 to:

`4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5`.

A fresh execution of `color_network.py` stops because that input is missing. The exact source archive was not located in the complete Library ZIP filename sweep or GitHub code search in this pass. Therefore the reported 1,179-component run is not yet independently reproduced from original CNF bytes.

A separate payload-level audit was performed on the stored CIPC170 registration records, without claiming source-CNF reconstruction:

- Parsed all 1,179 registrations.
- Confirmed that all 48 signed coordinate-view IDs (0–47) occur.
- Inverted each recorded CIPC170 permutation/mask mapping to reconstruct its original 256-bit truth table.
- Recomputed all 4,716 ordinary boundary counts; zero mismatches against the stored per-registration tables.
- Recomputed all 4,716 weighted boundary values using the six internal-variable weights specified by the archived replay code.
- Recomputed both aggregate SHA-256 digests exactly:
  - counts: `1238de27ad6661368618313bfa85db074ea4fe1c52ffb31d73c0e5b91238707c`
  - weighted: `18514d689b2bb78cced07a193696f589fb209e1efdd665fed062ffe8f93d8fdb`

This establishes internal consistency of the published registration payload and its aggregate receipts. It does **not** authenticate those registrations against the missing original CNF source. Source-incidence-derived Brown-triple addresses and a native Rust fixture for all 1,179 components remain blocked until the exact source archive is recovered. The 48 local signed coordinate views remain a separate concept from the Brown sphere's geometric 48-view action unless an explicit source mapping is tested.


## 2026-12-11 CIPC203 source-chain recovery and fresh replay — PASS

The missing source archive has now been recovered from the original GitHub Actions artifact, so the earlier source-chain blocker recorded above is superseded:

- Historical run `48185277801`, artifact `16228962279`.
- Exact archive SHA-256: `4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5`.
- All four source CNF hashes match the embedded manifest.
- Fresh CIPC169 replay reproduced all 1,179 local components and the 8,794-node shared bank; three w28 exact full contractions matched their manifest counts. No full w48 contraction is claimed.
- Fresh CIPC203 replay against original CNFs reproduced 301,824 truth cells, 1,207,296 complete color-view checks, 4,716 ordinary and 4,716 weighted boundary checks, and 26,244 partial-assignment checks.
- Independently applying each CIPC170 six-variable permutation/sign mask to the source-derived truth table matched all 1,179 stored transformed truth tables; all 48 view IDs occurred and there were zero mismatches.
- Both frozen aggregate SHA-256 receipts matched exactly: ordinary `1238de27ad6661368618313bfa85db074ea4fe1c52ffb31d73c0e5b91238707c`, weighted `18514d689b2bb78cced07a193696f589fb209e1efdd665fed062ffe8f93d8fdb`.

Full details: [CIPC203 source-backed replay report](CIPC203-SOURCE-BACKED-REPLAY-20261211.md).

This is a fresh source-backed Python/NumPy reference replay and independent source-to-view audit, not yet the native Rust 1,179-component acceptance gate. The next step is to port the decomposition, local-function replay, 48 six-variable views, color checks, and partial controls to the existing Rust 1.81 crate. Keep those 48 local six-variable transforms distinct from CIPC145's B3 signed permutations on three geometric coordinates and from CIPC204's C3 index adapter.


### Native CIPC203 acceptance completed

The full 1,179-component source-backed native Rust 1.81 gate is now PASS. The exact archive and four CNF pins are checked by the test; source decomposition, original and registered DAG PLAY, four color references, and partial controls are independently replayed in Rust.

- Native source module: `native/src/cipc203_full_source.rs`
- Dedicated workflow: [run #48862818396](https://github.com/JesseBrown1980/P-NP/actions/runs/48862818396)
- Receipt: `components=1179, truth=301824, color=1207296, ordinary=4716, weighted=4716, partial=26244, bank_nodes=8794, registered_nodes=5577`
- Rust 1.81 full-corpus test PASS; strict Clippy zero-warning PASS; locked release build PASS.

This closes the full native local-component gate. The global w48 contraction and the separate mapping from six-variable local views to the three-coordinate B3 Brown geometry remain open.
