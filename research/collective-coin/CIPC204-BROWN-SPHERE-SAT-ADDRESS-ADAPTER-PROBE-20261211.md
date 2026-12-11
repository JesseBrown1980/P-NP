# CIPC-204 — CIPC59 SAT bank to Brown triple-address adapter probe

Date: 2026-12-11

## Purpose

This is the first executable bridge between the existing CIPC59 SAT descriptor bank and the existing CIPC125 Brown triple-address construction. It is an **index adapter diagnostic**, not a replacement SAT engine, not a new sphere design, and not a capacity or complexity proof. The authenticated SAT bank remains the payload store.

## Recovered and replayed source archives

The original ZIPs were recovered from the project file library, then SHA-256 and ZIP CRC checked before replay.

| Archive | SHA-256 | Replay result |
|---|---|---|
| CIPC56 finite SAT | \`af154f6183a07c0be2949ce3d6c784951887876d5d324dc1175a9d216a7b371c\` | experiment + independent audit PASS |
| CIPC57 SAT separators | \`6b23089cce1da3d1abeb818911a9d4608be7d3b8f32b3f5f42e4ea74d41081a5\` | experiment + independent audit PASS |
| CIPC58 automatic separators | \`06a95047b6ea717ccfbbedcf54719689a6fdcbe47c9ed2a0aced38b851be60de\` | experiment + independent audit PASS |
| CIPC59 stateful addresses | \`3fce58ac77ce019f764d11a435b6e345fa272ebb8bdb8b7eff27cefd95bd7ff6\` | experiment self-checks PASS |
| CIPC125 Brown sphere triple registration | \`3862b6408231752579484e6ab6c3474b02c22414f654ac14e3e5daf28a2c1ac7\` | triple, Pascal and independent verifier PASS |

### Replay totals

- **CIPC56:** 144 CNFs; 82 SAT / 62 UNSAT; 3,354,624 assignments independently checked in C; 5,481 completion-count checks.
- **CIPC57:** 64 modular CNFs; 51 SAT / 13 UNSAT; 24 unstructured controls; 64 Z3 decisions and 32 whole-space bitset counts agreed. Independent audit: 77,824 local assignments, 10,624 boundary assignments, 51 witnesses.
- **CIPC58:** 32 flat CNFs; 20 SAT / 12 UNSAT; 113 inherited/discovered block hits, one novel acquisition, eight fallback cases. Independent audit: 60,928 local assignments, 4,008 endpoint assignments and 20 witnesses. The inherited matcher was slower than cold compilation on this small corpus; matching overhead remains material.
- **CIPC59:** four 4,096-record streams; 9,216 scalar assignment tests, 131,072 separator-count comparisons, 95,608 witness checks and nine malformed controls rejected. Selected packets used 21,716 paid bytes versus 24,852 fixed-mode bytes (12.62% reduction), excluding the shared bank and interpreter.
- **CIPC125:** 307,152 independent cyclic checks; 155,392 local SAT assignments; 2,428 factor entries; 4,856 rotation-index checks; 192 frozen Gram certificates; 576 transported views; 17,280 principal-minor checks; 576 changed-entry controls rejected.

These replays confirm the archived finite test results under the current runtime. They do not extend the original finite test domains or change the claims recorded by those protocols.

## Adapter construction

For each of the nine authenticated CIPC59 bank descriptors:

1. Apply the existing CIPC59 C3 action to internal variable labels 3, 4 and 5.
2. For each of the three orientations, count occurrences of variables 3, 4 and 5 in the transformed clauses. This produces a nonnegative integer point \`(a,b,c)\).
3. Use the CIPC125 triple-address construction: rank the point and its two cyclic rotations, encode each rank in its existing prime-order channel, and decode all three channels independently.
4. Rebind the recovered point to the exact CIPC59 descriptor using the authenticated bank slot and orientation. Verify the canonical descriptor SHA-256.

The adapter uses the CIPC125 rank/unrank, cyclic rotation and three-channel subgroup-decoding rules (source file in the recovered archive: \`cipc125/triple125.py\`, SHA-256 \`c4627ef3845de1c8096ecec4647331c1986b1f2d9957f751cd7013b38e67fffe\`). The SAT bank anchor is CIPC58's final bank SHA-256 \`53696c2f357df9e6a24c72b6a0ce01ed60e5ac7ce412bc03ee146953bd7c2e87\`, included in the CIPC59 archive.

## Probe results

<badge color="success">27/27 records rebound</badge>

- 27 descriptor variants; 27 unique full descriptor digests.
- 24 unique raw degree points and eight unique C3 orbits.
- All 81 channel round-trips succeeded (three channels for each of 27 variants).
- All 27 records rebound to their exact original clause descriptor.
- All 27 address packets were distinct.
- 270 one-byte mutation controls were rejected against the trusted external packet digests.

**Critical collision finding:** degree point alone is not an injective SAT descriptor. Three point values repeat: \`(11,7,8)\`, \`(8,11,7)\`, and \`(7,8,11)\`. The orbit represented by \`(7,8,11)\` contains six descriptor variants from two different bank slots. The bank-slot and orientation fields are therefore necessary; dropping them would merge distinct SAT payloads.

Each diagnostic packet is 10 bytes: one byte for total degree, one for the ternary depth, three 16-bit channel residues, one bank slot and one orientation. The 27 packets total 270 bytes. That is **not a compression result**: the 3,108-byte authenticated bank and decoder remain required, and the 32-byte external packet digest per record is not included in the 270-byte figure. This probe establishes a working address-to-payload binding and exposes the collision structure; it does not show that this address is smaller or faster than CIPC59's existing 5-bit descriptor index.

## Native Rust replay

The adapter's acceptance fixture is committed at `native/fixtures/cipc204_cipc59_brown_triple.hbp`. The dependency-free native Rust replay is `native/src/cipc204_brown_triple.rs`, registered in the native test crate. It uses the existing `native/src/sha256.rs` implementation and the exact integer prime-channel, rank/unrank, cyclic-rotation and decode rules from CIPC125.

The fixture SHA-256 is `54b2043e0cb1609a60e6f7ee46b073d00aaead84254ac370fee1a5163f94e0a4`; its source archive and SAT bank anchors are recorded in its first three lines. The independent Python diagnostic used to construct and cross-check the fixture was run from the recovered archive; it is not retained as executable repository code, preserving the repository's Rust-only acceptance rule.

Native Rust 1.81 test suite, zero-warning Clippy and locked release build passed in workflow run #48853257669. The local native replay was subsequently rerun after the Windows LF checkout safeguard: 173/173 native tests passed, including the CIPC-204 test, and strict Clippy passed. This confirms the committed adapter replay; it does not close the broader integration gates below.

## Acceptance boundary and next gate

**Accepted in this probe:** source archive identity, C3 point transport, three-channel address round-trip, exact descriptor rebind for this 27-record bank, and collision detection.

**Still open:** mapping the full CIPC145 48 signed views without conflating them with this C3 action; integration with the CIPC147 27-coordinate fold; exact-fill/first-overflow on the actual resident store; end-to-end CIPC56–59 retrieval through the combined Brown-sphere adapter; and unchanged scale-up to CIPC203.

The native port and archived-bank replay are complete. The next implementation step is the bounded resident-store/retrieval harness described above. Do not remove the bank slot, orientation, or authenticated descriptor binding. Do not claim a P=NP result.
