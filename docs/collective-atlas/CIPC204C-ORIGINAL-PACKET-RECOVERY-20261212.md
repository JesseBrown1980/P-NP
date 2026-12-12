# CIPC204C — Original CIPC59 packet recovery and complete reference replay

Date: 2026-12-12  
Status: ORIGINAL ARCHIVE RECOVERED; COMPLETE PYTHON REFERENCE REPLAY PASS; NATIVE FULL-PACKET REPLAY PENDING

## 1. Original archive recovered

The complete source archive was located in the user's Library as `cipc59_stateful_addresses.zip` and materialized for byte-level verification.

- Archive size: 2,156,467 bytes
- SHA-256: `3fce58ac77ce019f764d11a435b6e345fa272ebb8bdb8b7eff27cefd95bd7ff6`
- ZIP integrity: `unzip -t` passed
- Internal source: `experiment.py`, SHA-256 `48185e8b9b737af21df60e24fe16a447945004d7bc4d796921e798350a7e6594`
- Internal README: `README.md`, SHA-256 `37c37b0e398e4e5e10adc11f39881cb2976be778d2db19d201a2c55f897f9554`
- Results receipt: `results.json`, SHA-256 `144659332c467d339fba499a13eb6380713dcb668a3a2d68d571f45bc15e6707`
- Authenticated SAT bank: 3,108 bytes, SHA-256 `53696c2f357df9e6a24c72b6a0ce01ed60e5ac7ce412bc03ee146953bd7c2e87`

This corrects the earlier statement that the complete escape and mixed packets had not been located. They are present in the recovered original archive.

## 2. Complete original packet inventory

All eight packet files are present. Each file's byte length and SHA-256 are recorded in the archive's `SHA256SUMS` and reproduced here.

| Stream | Mode | Bytes | SHA-256 |
|---|---:|---:|---|
| orbit | 0 | 2,605 | `73a4f1a174976ae748d56c3d392001ed64bedaee4b6dba087ff20368d87935c6` |
| orbit | 1 | 583 | `9ba3895436f0631596e435e8f2fb0abea6e4d553adf8fb7f45fb6aa67affaa86` |
| mixed | 0 | 2,605 | `7c54419bafe16b73cb5213fe3f78446cdc20081160c19e7ae81da7058169fd0b` |
| mixed | 1 | 2,195 | `a05e7ef456c98492a1e19a85487cc9035757d3e48bbb1a6daef4b4ad5d2fa9bc` |
| random | 0 | 2,605 | `f6a2ac1be4d619abd6fe6930980e49c901ce6f7d7da55a17e1bf7a2280d0cc48` |
| random | 1 | 3,750 | `441958157ff23fd061618dd9e618e1f40bb6852111966e502883e5e80949b1aa` |
| escape | 0 | 16,909 | `069297a74b20d10fcdae8638bbb72404fcb956e0a9af418da0449a2b59bf6485` |
| escape | 1 | 16,205 | `5f858419bbee79f6d2d7832857ce0579d923499c1a25887da7b1926472330748` |

The earlier 10-record escape-prefix fixture is retained as a small diagnostic, not as a substitute for the complete 4,096-record escape stream.

## 3. Fresh complete reference replay

Extracted the recovered archive and ran its original `experiment.py` with Python 3.11 standard library. The script authenticates both included parent archives, rebuilds the bank/index, regenerates all eight complete packets, verifies each regenerated packet against the archived SHA-256, replays all four 4,096-record streams in both modes, checks scalar assignments/counts/witnesses, and exercises malformed controls.

Fresh replay result:

- Parent manifest checks: 15
- Authenticated bank: 3,108 bytes
- Distinct descriptors: 36 (27 known plus nine unknown variants)
- Scalar assignment checks: 9,216
- Separator-count comparisons: 131,072
- Witness checks: 95,608
- Malformed/negative controls rejected: 9
- All eight packet digests reproduced exactly: PASS

The regenerated mode-one packets decode to the original record sequences. The mixed stream uses 3,134 moves, 733 runs, and 962 resets. The escape stream uses 408 literal escapes. The random stream demonstrates why the stateful mode cannot be assumed to win: its mode-one packet is 3,750 bytes versus 2,605 bytes for mode zero, so the selector chooses mode zero.

## 4. Cost accounting retained

| Stream | Mode 0 paid bytes | Mode 1 paid bytes | Selected paid bytes |
|---|---:|---:|---:|
| orbit | 2,637 | 615 | 615 |
| mixed | 2,637 | 2,227 | 2,227 |
| random | 2,637 | 3,782 | 2,637 |
| escape | 16,941 | 16,237 | 16,237 |
| **Total** | **24,852** | **22,861** | **21,716** |

Paid bytes include the 32-byte trusted external packet digest for each packet. The shared 3,108-byte bank and decoder/interpreter are additional costs. Aggregate selected-mode savings are 12.62% relative to the fixed mode-0 packets for these four deterministic streams, excluding shared bank/interpreter costs. This is a bounded packet-address compression result, not a SAT solving speedup or a general CNF compression guarantee.

## 5. Native Rust follow-up and resident store

The native Rust decoder has passed:
- the complete 4,096-record orbit mode-one packet;
- the archived 10-record escape-prefix packet;
- all 27 source-bank address-to-payload rebindings.

The complete original escape and mixed packet bytes are recovered and independently reference-replayed, but byte-exact full mixed/escape fixtures have not yet been added to the Rust tests. Therefore **full native replay of all eight packets remains open**.

A bounded `ResidentStore` is now implemented in `native/src/cipc204_brown_triple.rs`. It:
- validates payload shape, canonical digest, all four assignment-region counts, and witnesses;
- checks each inserted payload against the exact source-derived payload for that address;
- embeds and checks both the bank SHA-256 and source archive SHA-256 in the serialized store header;
- supports canonical export/import, deterministic address order, and idempotent reinsertion;
- tests 27-entry exact fill, capacity-26 first overflow with byte-identical prior state, roundtrip/restart equivalence, tampering, wrong-bank anchors, truncation, and a forged-but-self-consistent payload.

The first CI attempt reported 180/180 native tests passing but strict Clippy rejected one digest-string construction. That Clippy issue was corrected. The subsequent run passed the Rust 1.81 test/Clippy/locked-release step. A new CI run is now queued for the added source-payload binding and explicit store bank/archive anchors; do not treat that newest change as accepted until its full workflow completes.

Next gates:
1. Add byte-exact full mixed and escape fixtures to the native test environment.
2. Add Rust tests for complete mode-one mixed and escape streams and both mode-zero controls.
3. Compare decoded record sequences with the original reference packet sequences, not only record counts.
4. Keep the independent literal count/witness checks and source-address payload resolution.
5. After CI acceptance, measure serialized store bytes and separately measure actual process memory before making any memory-capacity claim.

## 6. Claim boundary

This closes the original-source recovery gap and reproduces the archived CIPC59 packet experiment in its reference implementation. It does not close the native full-packet gate, resident SAT payload storage, capacity/overflow acceptance, arbitrary-CNF recognition, or any standard P=NP proof.
