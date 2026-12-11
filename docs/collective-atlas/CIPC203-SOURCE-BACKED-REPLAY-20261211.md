# CIPC203 — source-backed 1,179-component replay

Date: 2026-12-11  
Repository: `JesseBrown1980/P-NP`  
Status: source-backed Python reference replay PASS; native full-corpus Rust replay remains the next acceptance gate.

## 1. Original source recovered

The exact CIPC169 production archive was recovered from the original GitHub Actions artifact:

- Workflow run: `48185277801`
- Artifact ID: `16228962279`
- Artifact name in the historical CIPC169 record: original production source
- Archive size: `1,593,372` bytes
- SHA-256: `4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5`
- ZIP CRC test: passed; 17 archive members.

This is the exact digest pinned by the archived CIPC169 replay code. The four source CNFs used in the 1,179-component run all match their source manifest hashes:

| Source | Variables | Clauses | Boundary | Components | CNF SHA-256 |
|---|---:|---:|---:|---:|---|
| `net_dense_w28_bank_r0` | 1,216 | 4,356 | 28 | 198 | `82a0e1ae8a00ef5c4c4edeb83291fe7386d2fd9877adcc83cb8da69003527f89` |
| `net_dense_w28_unseen_r1` | 1,252 | 4,789 | 28 | 204 | `71e9763fc234d221e771f0127e40c8f800775ef8af93416006a9d855e2e60d1e` |
| `net_dense_w28_unseen_r2` | 1,258 | 4,776 | 28 | 205 | `0552a26b43b19577cbe1e2bdedaf66c06ef7d206199c10957770754caf67f0de` |
| `net_dense_w48_unseen_r2` | 3,480 | 13,543 | 48 | 572 | `7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9` |

Total: **1,179 local components**. Each component has six interior variables and two boundary variables under the source-defined degree-greater-than-seven cut.

## 2. Fresh CIPC169 source replay

Re-ran the archived `cipc169.py` against the recovered original archive. The four rows reproduced their recorded component counts, node statistics, ordinary/weighted boundary tables, and shared-bank totals.

- Shared canonical bank: **8,794 nonterminal nodes**.
- Separate reduced-DAG occurrences: **30,704**.
- Difference: **71.3588% fewer node records** before registration, allocator, mapping, and payload overhead.
- This is structural node reuse, not byte compression or a general runtime speedup.

The original exact-integer min-fill contraction script was also rerun for the three w28 inputs. All three complete counts matched the source manifest; induced widths were 19, 18, and 18. The w48 input remains a local-component replay only: no full w48 contraction is claimed.

## 3. Fresh CIPC203 color-network replay

Re-ran `color_network.py` using the recovered source CNFs and the archived CIPC170 registration payload.

| Check | Fresh result |
|---|---:|
| Source-derived registrations | 1,179 |
| Original truth cells checked | 301,824 |
| Relative-color complete assignments | 1,207,296 |
| Ordinary boundary comparisons | 4,716 |
| Weighted boundary comparisons | 4,716 |
| Partial-assignment checks | 26,244 |
| Partial results definite | 13,359 |
| Partial results unknown | 12,885 |
| Unknowns hiding an unsatisfiable completion | 6,545 |

Every source registration's `case`, two boundary addresses, and six interior addresses matched the corresponding CIPC170 record.

A separate direct source-to-view reconstruction applied each record's registered six-variable permutation and sign mask to the source-derived truth table. **All 1,179 transformed truth tables matched their stored `truth_hex` exactly; zero mismatches. All 48 view IDs (0–47) occur.**

The independent registration-payload auditor also returned zero table mismatches and recomputed both aggregate hashes exactly:

- Ordinary counts: `1238de27ad6661368618313bfa85db074ea4fe1c52ffb31d73c0e5b91238707c`
- Weighted counts: `18514d689b2bb78cced07a193696f589fb209e1efdd665fed062ffe8f93d8fdb`

These results now authenticate the CIPC203 registration payload against the recovered original CNFs, rather than only checking consistency within the detached payload.

## 4. Geometry and view boundaries

Do not merge these transformations by name alone:

1. CIPC169/CIPC170's 48 local transformations act on the **six internal Boolean variables** using 12 cyclic/reversed permutations and four sign masks.
2. CIPC145's 48 geometric views are the **B3 signed-permutation action on three coordinates** (six permutations and eight sign masks).
3. CIPC204's existing Brown C3 triple adapter is an **index-only cyclic address diagnostic** for the CIPC59 descriptor bank.

The fresh CIPC203 source replay verifies item 1. It does not yet prove an equivalence between items 1 and 2, nor does it apply the CIPC204 Brown triple address to all 1,179 components. The source-derived Brown-sphere mapping must preserve the full source registration, view ID, orientation/sign data, boundary addresses, and decoder/payload binding; collisions cannot be silently discarded.

## 5. Next native acceptance gate

Port the already-replayed source decomposition and checks into the existing Rust 1.81 crate, using the recovered artifact as a pinned source input:

1. Verify the archive SHA-256 and all four CNF hashes in Rust.
2. Parse DIMACS and independently reconstruct the degree-greater-than-seven boundary and all 1,179 six-interior/two-boundary components.
3. Recompute each local Boolean function and compare all four boundary entries.
4. Replay the 48 registered six-variable local views and exact weighted PLAY.
5. Reproduce the four relative-color views and partial-assignment controls using integer-only Rust.
6. Compare the resulting registration and aggregate receipts with the frozen CIPC170 hashes.
7. Only then run the separate CIPC145 B3 / CIPC146 chamber adapter against the complete source registration set, retaining explicit mapping metadata and collision accounting.

No standard P=NP result, arbitrary-CNF complexity bound, full w48 contraction, or geometric B3 equivalence is claimed by this replay.


## 6. Native Rust 1.81 full-corpus replay — PASS

The source-backed gate is now implemented in `native/src/cipc203_full_source.rs` and runs through a dedicated workflow that downloads the exact historical artifact, checks its SHA-256, and extracts only the four pinned CNF inputs for the test.

- Commit: `63d8b6065a523d827eaff223d4c877017c698a7f`
- Workflow run: [CIPC203 source-backed native replay #48862818396](https://github.com/JesseBrown1980/P-NP/actions/runs/48862818396)
- Rust: `1.81.0`
- Full native source-backed test: **PASS**
- Strict Clippy: **PASS**, zero warnings
- Locked release build: **PASS**

Native test receipt:

```
CIPC203_NATIVE_SOURCE|components=1179|truth=301824|color=1207296|ordinary=4716|weighted=4716|partial=26244|bank_nodes=8794|registered_nodes=5577|PASS
```

The Rust test independently parses all four DIMACS files, rebuilds the source degree cut and 1,179 six-interior/two-boundary components, verifies source archive and CNF hashes, recomputes the local Boolean truth tables, checks ordinary and weighted boundary PLAY through both original and registered DAG banks, tests all four relative-color references over every complete local assignment, and repeats all 26,244 partial controls. The original bank contains 8,794 nodes; the 48-view registered bank contains 5,577 nodes.

This closes the native full-corpus local-component acceptance gate. It does not perform the global w48 contraction, prove arbitrary-CNF complexity bounds, or establish equivalence between six-variable local views and CIPC145's three-coordinate B3 geometry.
