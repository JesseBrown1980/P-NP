# CIPC204C Native Full-Stream Replay Acceptance Specification

Status: implementation pending. This document defines the next native acceptance gate; it does not mark the gate passed.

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
| `orbit_1.bin` | 583 | `9ba3895436f0631596e435e8f2fb0abea6e4d553adf8fb7f45fb6aa67affaa86` |
| `mixed_1.bin` | 2,195 | `a05e7ef456c98492a1e19a85487cc9035757d3e48bbb1a6daef4b4ad5d2fa9bc` |
| `random_0.bin` | 2,605 | `f6a2ac1be4d619abd6fe6930980e49c901ce6f7d7da55a17e1bf7a2280d0cc48` |
| `random_1.bin` | 3,750 | `441958157ff23fd061618dd9e618e1f40bb6852111966e502883e5e80949b1aa` |
| `escape_1.bin` | 16,205 | `5f858419bbee79f6d2d7832857ce0579d923499c1a25887da7b1926472330748` |

The complete eight-packet archive remains the authoritative byte-level reference. The table lists the packets needed to exercise the native mode-one path and the mode-zero selector case.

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

**Verification status:** implementation and fixed CPython reference vectors are committed. The reference vectors were independently read from CPython 3.11: the first five `getrandbits(32)` values are `4234538378, 3955220340, 3181450985, 1355299844, 4146737491`; the bounded-index test vectors are also frozen in the Rust tests. Rust test execution and CI confirmation remain pending because no workflow run is currently visible for these branch commits. This checkpoint does not claim that the generated streams or native mixed/escape replay pass.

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

- [ ] CPython-compatible deterministic generator implemented in test-only Rust.
- [ ] Generated packet hashes match all required frozen anchors.
- [ ] Mixed and escape native mode-one replay each produce 4,096 records.
- [ ] Record-by-record reference comparison passes for all four streams.
- [ ] Counts and witnesses are independently verified for every literal record.
- [ ] Negative controls pass.
- [ ] Rust 1.81, offline locked build, strict Clippy, and full repository CI pass.
- [ ] PR description and collective atlas updated with the actual run IDs and evidence.
