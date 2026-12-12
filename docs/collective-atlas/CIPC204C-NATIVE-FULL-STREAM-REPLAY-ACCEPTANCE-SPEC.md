# CIPC204C Native Full-Stream Replay Acceptance Specification

Status: the finite CIPC204C replay, native raw CIPC58 bank parser, source-slot/orientation tamper controls, two source-bound payload stores, and exact serialized inventory have passed the Rust 1.81 test/Clippy/locked-build and drift gates. Full repository workflows `48990520452`, `48990750366`, and `48991019060` have passed those gates; later unrelated project-wide checks for those runs were or are still running. A process timing/RSS ledger is implemented, and its direct CI-log output is being validated in run `48991660579`.

## Frozen reference inputs

The authoritative source is the recovered CIPC59 archive and its original `experiment.py`. The replay seed is the integer `590043046721`. Stream construction order is significant because one Python PRNG instance is consumed continuously across all four streams:

1. `orbit`
2. `mixed`
3. `random`
4. `escape`

Each stream contains 4,096 records. The generator uses Python `random.Random`, `randrange`, and `choice`; it must not be replaced by Rust's default RNG or by a merely statistically similar generator.

## Required exact packet anchors

| Packet | Bytes | SHA-256 |
|---|---:|---|
| `orbit_0.bin` | 2,605 | `73a4f1a174976ae748d56c3d392001ed64bedaee4b6dba087ff20368d87935c6` |
| `orbit_1.bin` | 583 | `9ba3895436f0631596e435e8f2fb0abea6e4d553adf8fb7f45fb6aa67affaa86` |
| `mixed_0.bin` | 2,605 | `7c54419bafe16b73cb5213fe3f78446cdc20081160c19e7ae81da7058169fd0b` |
| `mixed_1.bin` | 2,195 | `a05e7ef456c98492a1e19a85487cc9035757d3e48bbb1a6daef4b4ad5d2fa9bc` |
| `random_0.bin` | 2,605 | `f6a2ac1be4d619abd6fe6930980e49c901ce6f7d7da55a17e1bf7a2280d0cc48` |
| `random_1.bin` | 3,750 | `441958157ff23fd061618dd9e618e1f40bb6852111966e502883e5e80949b1aa` |
| `escape_0.bin` | 16,909 | `069297a74b20d10fcdae8638bbb72404fcb956e0a9af418da0449a2b59bf6485` |
| `escape_1.bin` | 16,205 | `5f858419bbee79f6d2d7832857ce0579d923499c1a25887da7b1926472330748` |

The original archive remains the authority. All eight rows are now checked by the native packet-regeneration test.

## Generator compatibility requirements

A Rust test-only generator must reproduce CPython's integer-seeded MT19937 stream and its bounded-integer selection behavior exactly. In particular:

- Preserve Python's integer seed initialization semantics, including the seed's multiword handling.
- Match `getrandbits(k)` bit ordering and word consumption.
- Match `_randbelow(n)` rejection sampling rather than using modulo reduction.
- Match `choice(sequence)` by using the same bounded-index operation.
- Use one RNG instance across the four streams, in the listed order.
- Preserve the original short-circuit evaluation order in each stream's conditional expression. Skipped random calls must remain skipped.

Do not accept a generator merely because record counts or aggregate statistics match. Exact packet SHA-256 is the gate that proves the generator recreated the same reference bytes.

## Implementation checkpoint — 2026-12-12

The test-only Rust module `native/src/cipc204_cpython_rng.rs` now implements the CPython integer-seeded MT19937 initialization path, 32-bit `getrandbits`, rejection-based `_randbelow`, and the bounded-index operation used by `choice`. It includes fixed expected-value tests for seed `590043046721`. The module is registered only under `cfg(test)`; production code is unchanged.

The frozen packet table above was also corrected against the recovered archive: the earlier draft had mismatched filenames and digests for the orbit and random mode-one rows. The corrected rows now use the original archive's byte lengths and SHA-256 values.

**Verification status at that checkpoint:** implementation and fixed CPython reference vectors were committed, but Rust execution was still pending at the time. The corrected RNG test subsequently passed in Rust 1.81 CI run `48984701148`. The later native generator and full-stream byte/replay tests are recorded in the following checkpoint.


## Implementation checkpoint — native full-stream generator (2026-12-12)

The test-only module `cipc204c_native_four_stream_generator` in `native/src/cipc204_brown_triple.rs` now:

- Resolves all 27 known descriptors from the source-authenticated manifest.
- Reconstructs the nine unknown descriptors by applying the original sign flip to variable 3 in each of the nine base-bank rows.
- Uses one `PythonRandom` instance continuously across `orbit`, `mixed`, `random`, and `escape`, preserving the original conditional short-circuit order.
- Encodes both historical packet modes with the original 45-byte header and bit grammar.
- Checks the exact byte length and SHA-256 of all eight archived packets.
- Feeds each generated mode-one packet to the native decoder, requires 4,096 records, and compares the decoded record sequence exactly, including literal clauses, four-region counts, and witnesses.
- Checks the archived move, run, reset, and escape totals for each mode-one stream.

**Verification:** CI run `48985619167` completed the Rust 1.81 native test, zero-warning Clippy, and locked release-build step successfully with the generator. That step includes the eight packet-anchor assertions and all four native mode-one record comparisons. A follow-up run for commit `26b4a1c9` is in progress. The overall workflow's later source/evidence checks have not yet all completed. This checkpoint does not claim a general SAT speedup or a P=NP proof.


## Independent literal oracle, decoder negatives, and resident payload binding (2026-12-12)

The full-stream test now uses a separate 256-assignment bitset oracle for each distinct escaped descriptor. It constructs eight variable masks, combines clause masks, derives the four region counts and first witnesses, and directly tests each witness against the original literal clauses and its region. It does not call the decoder's count routine to produce these expected values.

The native mode-one decoder also has structural negative controls for: a move without predecessor state, the reserved tag, an address outside 0–26, a mismatched bank anchor, a record-count truncation, inconsistent packet framing, nonzero padding, trailing bits, and a truncated literal escape.

Before replay, the test fills a 27-entry `ResidentStore` using source-derived SAT payload bodies. For every decoded bank-address record across the four mode-one streams, it checks the slot and orientation metadata and retrieves the matching source-authenticated descriptor digest from the resident store. The latest follow-up additionally exports and restores that store before reading it, so replay uses the restored payload store rather than only the in-memory pre-export instance.

**Verification:** CI runs `48986122214` and `48986174825` both passed the Rust 1.81 native tests, zero-warning Clippy, locked release build, and legacy/non-Rust drift check. These runs include the bitset oracle, decoder negatives, and source-authenticated resident lookup. The additional serialized-store restore path from commit `c7055942` passed the native test, Clippy, and locked release-build gate in CI run `48986281139`; the later workflow checks are still running.

A separate fresh execution of the archived Python `experiment.py` from the recovered original CIPC59 archive also reproduced all eight packet files exactly. It passed 15 parent-manifest checks, verified the 3,108-byte bank and 36 distinct descriptors, completed 9,216 scalar assignment checks, 131,072 region-count checks, 95,608 witness checks, and rejected all 9 archived malformed/corrupt controls.


## Native raw CIPC58 source and payload-store acceptance (2026-12-12)

The original CIPC58 `final_bank.json` is embedded byte-for-byte as `native/fixtures/cipc204_cipc58_final_bank.hbp`. Its exact length is 3,108 bytes and its SHA-256 is `53696c2f357df9e6a24c72b6a0ce01ed60e5ac7ce412bc03ee146953bd7c2e87`.

Native Rust includes a dependency-free parser which authenticates the raw bytes, enforces canonical sorted keys and field order, recomputes each clause descriptor digest, and independently recomputes all four region counts and witnesses. The address resolver reconstructs the 27 C3 orientations from these raw source clauses. Negative controls reject raw source mutation, duplicate keys, a clause mutation under a recomputed outer test hash, swapped source slots, swapped fixture slots, and swapped C3 orientation metadata.

The 27 addressable payloads are held in a separate source-authenticated `ResidentStore`. The nine literal escapes are held in a separate source-authenticated `EscapePayloadStore`, keyed by the original bank source slot and reconstructed by flipping the sign of variable 3. The complete native stream replay reads bank records from the restored 27-entry store and literal records from the restored 9-entry escape store.

### Exact serialized inventory

| Item | Entries / clause records | Serialized bytes |
|---|---:|---:|
| Original CIPC58 bank | 9 source entries | 3,108 |
| Resident bank store | 27 descriptors / 618 clause records | 9,085 |
| Literal escape store | 9 descriptors / 206 clause records | 3,367 |
| Both stores | 36 distinct descriptors / 824 clause records | 12,452 |
| Original bank plus both stores | — | 15,560 |

These are exact format sizes. They are not process RSS or a scaling claim.

### CI checkpoints

- Run `48990520452`: raw CIPC58 source resolution, escape store implementation, native tests, Clippy, locked release build, and repository drift gate passed.
- Run `48990750366`: exact 36-descriptor serialized inventory assertions passed the same native and drift gates.
- Run `48991019060`: initial isolated integer timing/RSS subprocess test passed native, Clippy, locked release, and drift gates; the first implementation's output was hidden by libtest capture.
- Run `48991660579`: direct-file-descriptor output and separate post-store/full-workload RSS snapshots passed the complete 67-step workflow and established the single-sample baseline.
- Run `48992567370`: the immutable authenticated-bank cache and canonical escape-store record-order controls passed the complete 67-step workflow, including 190 native tests.
- Run `48993462384`: five-sample integer min/median/max timing ledger passed all 67 workflow checks, including 190 native tests, zero-warning Clippy, locked release build, and drift controls.
- The before/after timing and process RSS records are in [CIPC204C timing and memory ledger](CIPC204C-TIMING-AND-MEMORY-LEDGER-20261212.md). Resident/escape store validation and restored lookups improved substantially after caching the parsed CIPC58 bank. Other stages were similar or variable; the comparison is a baseline single sample versus a five-sample cached median, not a controlled statistical benchmark.

The full outer CIPC59 ZIP itself is not embedded as a Rust byte fixture. It was recovered and its archive SHA/ZIP integrity were checked independently. The original CIPC58 bank bytes inside it are embedded and authenticated natively.

## Native decoder acceptance

For each regenerated packet:

1. Verify its SHA-256 against the frozen archive anchor before decoding.
2. Decode with the production Rust `decode_cipc59_mode1` implementation.
3. Require exactly 4,096 output records.
4. Compare every decoded record, in order, against an independently generated reference sequence.
5. For bank-address records, verify address, slot, orientation, and source-authenticated descriptor digest.
6. For literal records, compare all three-literal clauses, canonical ordering, recomputed four-region counts, and witnesses.
7. Independently check every emitted witness against its literal clause set and region.
8. Require the expected stream-level escape/run/reset totals from the archived reference.
9. Retain malformed-packet, padding, digest, truncated-input, invalid-address, and trailing-bit negative controls.

The reference comparison must not call the native decoder to construct its expected values. The existing Python reference replay is the independent oracle; the Rust generator/decoder test must compare to frozen source-derived expectations or a separately emitted, authenticated reference record fixture.

## Known reference stream totals

- Mixed mode one: 3,134 move steps, 733 move runs, 962 absolute resets.
- Escape mode one: 408 literal escapes.
- Random stream: mode zero is selected because its packet is smaller than mode one.

## Scope and claims

Passing this gate establishes exact native reproduction and decoding of these four finite archived streams. It does not establish a general compression bound, a SAT runtime bound, a polynomial-time algorithm for arbitrary CNF formulas, or P=NP.

## Completion checklist

- [x] CPython-compatible deterministic generator implemented in test-only Rust.
- [x] Generated packet hashes match all eight frozen archive anchors in CI run `48985619167`.
- [x] Mixed and escape native mode-one replay each produce 4,096 records.
- [x] Record-by-record native comparison passes for all four streams.
- [x] Counts and witnesses are independently verified for every distinct literal descriptor, and every stream occurrence is compared record-by-record.
- [x] Structural malformed-packet negative controls pass in CI runs `48986122214` and `48986174825`.
- [x] Full 27-entry `ResidentStore` export→import restoration and decoded-address lookups pass in CI run `48986281139`.
- [x] Rust 1.81, offline locked build, strict Clippy, and full repository CI pass in run `48994062634` (191 native tests; independent published-evidence job also passed).
- [x] Both nested component-anchor tamper negatives pass in workflow `48996701432`.
- [x] Full workflow `48996701432` completed successfully: native Rust 1.81/integer-only/Clippy/source-replay job passed and independent published-evidence check passed.
- [x] Full workflow `48999160946` completed successfully: 191 native tests passed, strict Clippy and repository checks passed, and the independent published-evidence job passed.
- [x] Standalone 15,612-byte `CIPC204C_SOURCE_BUNDLE.hbp` is present in artifact `16627436069`, appears in `FINAL_MANIFEST.sha256`, and matches its manifest SHA-256; all 174 manifest entries were independently checked with zero missing files or mismatches.


## Unified source bundle — CIPC204C

The deterministic `C204BD01` source bundle combines the authenticated raw CIPC58 bank and both restored source-bound stores:

| Component | Bytes |
|---|---:|
| Header and three component lengths | 20 |
| Original CIPC58 bank | 3,108 |
| ResidentStore | 9,085 |
| EscapePayloadStore | 3,367 |
| SHA-256 footer | 32 |
| **Total** | **15,612** |

The bundle round-trip test validates all 36 authenticated descriptors (27 resident addresses plus 9 literal escape payloads), checks byte-identical export after import, and rejects a bad outer checksum, truncation, bad magic, and a modified raw bank even after recomputing the outer checksum. This test passed in workflow `48994062634`; the run reported 191 native tests passing, zero failing.

A subsequent commit adds two further checks: change the embedded ResidentStore bank anchor or EscapePayloadStore bank anchor, recompute the outer bundle checksum, and require the relevant nested importer to reject. Both controls passed in workflow `48996701432` as part of the native test suite. The run completed successfully with both the native Rust 1.81 acceptance job and the independent published-evidence verification job passing.


## Standalone artifact export — accepted (2026-12-12)

The exact `C204BD01` source bundle is now exported by the native bundle-roundtrip test into the workflow evidence directory and included in the uploaded evidence archive.

**Accepted workflow:** [`48999160946`](https://github.com/JesseBrown1980/P-NP/actions/runs/48999160946) completed with conclusion `success`. Both jobs passed:
- `native-rust181-int-only-clippy-sources-replay`: 67/67 steps completed; 191 native tests passed with zero failures; strict Clippy, locked release build, source replay, compiled-code integer-only checks, and repository acceptance checks passed.
- `published-evidence-independent-check`: 4/4 steps completed; the published evidence archive and its manifests/digests were independently checked.

**Uploaded evidence artifact:** `pnp-native-rust181-software-acceptance-evidence` (artifact ID `16627436069`).

| Evidence | Verified result |
|---|---|
| Artifact ZIP | 6,423,785 bytes |
| Artifact ZIP SHA-256 | `d7b0c11744b1adfad13d5eec5c6858dafee77cddaa0911fc07e42962ef04bef0` |
| `CIPC204C_SOURCE_BUNDLE.hbp` | 15,612 bytes |
| Bundle SHA-256 | `d5c4a1b630302e11b13cbff4055509fb6f828d6668611fadde609567b7008e8d` |
| Bundle format magic | `C204BD01` |
| Bundle internal SHA-256 footer | `fc30a83e9f6b7529753acf164a8a9737621ae312a008b7314607f3420573b84c` |
| Footer check | `SHA256(bundle_without_footer) == footer` |
| Manifest entry | `d5c4a1b630302e11b13cbff4055509fb6f828d6668611fadde609567b7008e8d  ./CIPC204C_SOURCE_BUNDLE.hbp` |
| Full manifest verification | 174 entries checked; 0 missing; 0 SHA-256 mismatches |

The bundle is now an actual member of the published ZIP, not merely a passing in-memory round-trip test. The archive digest reported by GitHub matches the downloaded ZIP bytes. The bundle footer, bundle manifest entry, and all other manifest entries were independently recomputed against the extracted archive.

### Artifact-export correction history

The earlier attempt (`48998355240`) exposed a workflow setup error: the bundle test attempted to write into `evidence/` before that directory existed. The source-bundle test itself had 190 passing tests and failed only at the file write. Commit `d71ccbc4c5310cd169cd93c1596033c8ae1f2752` added the directory creation before the native test suite. Replacement run `48999160946` then passed both workflow jobs and produced the verified artifact described above.

**Scope:** this completes the standalone source-bundle export and evidence-publication gate for the finite CIPC204C payload set. It is not a general SAT runtime result or a proof of P=NP. PR #95 remains draft.
