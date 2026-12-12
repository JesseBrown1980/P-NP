# CIPC204C — Full packet replay and resident-store acceptance

Status: ACCEPTED for the enumerated CIPC58/CIPC59 source family as of 2026-12-12. The native implementation reproduces the eight archived packet files byte-for-byte, replays the four 4,096-record mode-one streams, validates the 27-address ResidentStore and nine-entry EscapePayloadStore, and publishes the unified source bundle. Workflow `48999160946` passed both native and independent published-evidence jobs. The full evidence and artifact digests are recorded in `CIPC204C-NATIVE-FULL-STREAM-REPLAY-ACCEPTANCE-SPEC.md`.

## Accepted source and packet scope

The recovered CIPC59 archive is the authoritative reference. Its complete ZIP integrity and archive digest were checked outside the native Rust test; the original 3,108-byte CIPC58 bank is embedded and authenticated by the native parser. The test-only CPython-compatible generator reproduces all eight archived packet files by exact length and SHA-256. Native Rust performs the four 4,096-record mode-one replays and compares decoded records in order against independently established source-derived expectations.

The random stream's mode-one packet is larger than mode zero, so the original selector chooses mode zero for that stream. Both packet modes remain part of the eight-packet byte-exact reference table; this is a packet selection result, not a general compression or SAT-solving claim.

## Gate outcomes

| Gate | Result | Evidence |
|---|---|---|
| A — immutable inputs | PASS | Complete archive recovered; eight packet sizes and SHA-256 anchors recorded; embedded CIPC58 bank authenticated natively. |
| B — native packet replay | PASS | Eight packet anchors reproduced exactly; four 4,096-record mode-one streams decoded and compared record-by-record; malformed packet controls reject. |
| C — source-bound payload stores | PASS | 27-entry ResidentStore and nine-entry EscapePayloadStore; canonical export/import, restored lookups, nested source-anchor tamper rejection, and exact inventory checks. |
| D — bounded fill and overflow | PASS for tested bounds | 27-entry ResidentStore exact fill and capacity-26 first-overflow rejection preserve the prior store state. No claim is made beyond these tested bounds. |
| E — independent SAT checking | PASS for the enumerated descriptors | Independent 256-assignment bitset oracle recomputes literal descriptor counts and witnesses; witness validity is checked against original clauses. |

## Exact serialized inventory

| Item | Entries / clause records | Bytes |
|---|---:|---:|
| Original CIPC58 bank | 9 source entries | 3,108 |
| ResidentStore | 27 descriptors / 618 clause records | 9,085 |
| EscapePayloadStore | 9 descriptors / 206 clause records | 3,367 |
| Both stores | 36 descriptors / 824 clause records | 12,452 |
| Original bank plus both stores | — | 15,560 |
| Unified `C204BD01` bundle | 36 authenticated descriptors | 15,612 |

The 15,612-byte bundle includes a 20-byte header and component lengths, the 3,108-byte source bank, both serialized stores, and a 32-byte SHA-256 footer. Workflow `48999160946` published `CIPC204C_SOURCE_BUNDLE.hbp`; its SHA-256 and the full archive manifest are independently recorded in the acceptance specification.

## CI acceptance

- Workflow `48999160946`: native job 67/67 steps passed; 191 native tests passed with zero failures; strict Clippy, locked release build, source replay, integer-only compiled-code checks, and repository acceptance checks passed.
- The independent published-evidence job passed 4/4 steps.
- Artifact `16627436069` contains the standalone source bundle. All 174 entries in `FINAL_MANIFEST.sha256` were independently checked against the downloaded ZIP: no missing files and no SHA-256 mismatches.

## Remaining work and limits

1. Extend the store only with additional distinct, source-backed payloads and rerun the same identity, capacity, import/export, and independent-verification gates. Capacity beyond the tested 27 ResidentStore addresses and nine escape payloads remains OPEN.
2. A claim of 3,200 stored payloads requires 3,200 distinct authenticated payloads and full acceptance at that scale; the current 36-descriptor inventory does not establish that claim.
3. The CIPC59 ZIP itself was integrity-checked externally rather than embedded and revalidated byte-for-byte by native Rust. The embedded CIPC58 bank is authenticated natively.
4. Cross-runner performance comparisons require controlled measurements on multiple runners. The current five-sample ledger is an implementation baseline for one runner, not a statistical or asymptotic result.

## Acceptance language

The accepted work establishes exact reconstruction and native replay of the specified finite archived packet set, source-bound retrieval for the enumerated 27+9 descriptors, tested bounded store behavior, and integrity of the published evidence. It does not establish a polynomial-time algorithm for arbitrary CNF, an arbitrary-size storage bound, a general compression bound, or P=NP.