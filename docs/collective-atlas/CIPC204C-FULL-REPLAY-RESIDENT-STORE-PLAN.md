# CIPC204C — Full packet replay and resident-store acceptance plan

Status: partial implementation. Source-authenticated 27-entry ResidentStore is implemented and its prior code commit passed CI; full native mixed/escape packet replay and measured capacity beyond 27 remain open. A follow-up constructor-boundary check is awaiting CI.

## Verified starting point

The CIPC204B branch currently has a passing Rust 1.81 workflow for the source-derived 27-address resolver and the pinned 4,096-record orbit packet. The literal-escape fixture is a 10-record prefix containing one literal descriptor. The complete original CIPC59 archive has now been recovered from the user's Library and verified byte-for-byte; see `CIPC204C-ORIGINAL-PACKET-RECOVERY-20261212.md`. It contains all eight complete packet files, including `escape_1.bin` and `mixed_1.bin`. The archive SHA-256 and packet hashes are recorded in that recovery report. The original CIPC58 parent archive is included inside the CIPC59 archive and is checked by the reference replay. The current native Rust test fixtures still contain only the complete orbit mode-one packet and the 10-record escape prefix, so complete native mixed/escape replay remains open. Workflow run 48913283307 completed successfully: 180 native tests passed, zero-warning Clippy passed, and the locked release build passed. The ResidentStore now validates each entry against the exact source-derived payload and embeds both bank and original-archive SHA-256 anchors in its export format. A subsequent code change now rejects constructor capacities outside 1..=27 and adds boundary tests; that change still requires CI.

The reference replay now verifies the complete source archive and packet hashes. The native Rust tests must still independently authenticate and replay the complete packet bytes before that gate is accepted.

## Gate A — obtain complete immutable inputs

Before full native replay, add the complete original packet bytes (or a reproducible, independently authenticated source-fetch procedure) for:

- `orbit_1.bin`
- `escape_1.bin`
- `mixed_1.bin`
- the original CIPC58 source bank and CIPC59 archive

Record for every input: canonical source URL or repository commit, byte length, SHA-256, acquisition method, and license/provenance note. Preserve the original bytes unchanged. A prefix fixture must remain labelled as a prefix and must never stand in for a complete packet.

## Gate B — full native packet replay

Extend the existing mode-one decoder tests to consume the complete byte-exact packet files. For each packet, assert:

1. Packet SHA-256 and bank/archive anchor match independently recorded values.
2. Header version, record count, bit length, payload length, and zero padding are valid.
3. Every record decodes; no bits remain unconsumed.
4. Every bank address resolves to the exact source clauses and descriptor digest.
5. Every literal record is canonical, is not a disguised bank descriptor, and preserves its exact clause payload.
6. Every record's four region counts are independently recomputed; every returned witness satisfies the original clauses and belongs to the reported region.
7. Corruption controls reject altered packet bytes, wrong digest, wrong anchor, truncation at every structural boundary, invalid tags, invalid addresses, nonzero padding, and trailing bits.

Report separate totals for absolute-address records, move records, literal records, decoded clauses, and verified witnesses. Do not infer general SAT-solving performance from these replay counts.

## Gate C — resident payload store

The current implementation provides a bounded store whose payload is the canonical source-derived clause representation, not merely an address or digest. The address index resolves to the payload and metadata. Remaining work is to extend and independently audit: 

- deterministic canonical serialization;
- insert, lookup, enumerate, and exact-byte export/import;
- duplicate-key and digest-collision handling (reject inconsistent payloads);
- restart/reload equivalence;
- tamper detection for payload, index, metadata, and receipt;
- no partial state after a failed insertion.

Keep logical payload bytes, serialized store bytes, index bytes, receipt bytes, and measured process memory as distinct measurements. Never call logical serialized size “actual memory usage.”

## Gate D — exact fill and first overflow

Use a deterministic, published insertion order. For each configured capacity, record:

- maximum successful item count;
- exact serialized bytes at the last successful insertion;
- the next rejected insertion and its required bytes;
- whether rejection leaves the prior store byte-identical;
- results after export/import and restart.

Run at multiple capacity limits. A 27-entry pass proves only the tested 27-entry case. A 3,200-entry claim requires 3,200 distinct, authenticated payloads and the same full verification at that scale.

## Gate E — independent SAT checking

The verifier must be separate from the packet decoder and store implementation. For every stored descriptor, independently parse the exported payload, recompute the four region counts, and check each reported witness against the original clauses. Include known satisfiable and unsatisfiable controls. Preserve the exact source instance and verifier version in the receipt.

## Acceptance language

A pass at these gates establishes correctness of the tested packet replay, payload store, and bounded capacity measurements for the enumerated input family. It does not establish a polynomial-time algorithm for arbitrary SAT instances and does not prove P=NP. Any broader complexity claim requires a separate theorem covering arbitrary input size, runtime, and certificate verification.
