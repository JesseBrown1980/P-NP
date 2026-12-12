# CIPC204B — native CIPC59 mode-one decoder

This change extends the native Rust replay of the recovered CIPC59 stateful-address packet format.

## Mode-one tags

- `00`: stateful run; read an 8-bit run length minus one, then one direction bit per move. Moves remain inside the current three-address bank slot.
- `01`: absolute bank address; read five bits and require an address in 0..26.
- `10`: literal escape; read a six-bit clause count, then exactly three four-bit signed literals per clause.
- `11`: reserved and rejected.

## Literal validation

The decoder rejects truncated literals, repeated variables within a clause, noncanonical literal order, noncanonical clause-set order or duplicates, and literal descriptors that duplicate one of the 27 registered bank descriptors. A literal escape resets the stateful address history.

The Rust unit test constructs a canonical non-bank descriptor, encodes it using the recovered bit grammar, and checks that native decoding returns the exact clause payload. The pinned archived orbit packet independently exercises the reset and stateful-run paths across 4,096 records.

## Acceptance status and handoff



The prefix-only limitation described in the initial decoder checkpoint has been superseded. The native test-only generator now recreates all eight complete archived packet files byte-for-byte, and native tests replay the four complete 4,096-record mode-one streams. Literal escapes are checked against the source-authenticated `EscapePayloadStore`; bank addresses are checked against the restored `ResidentStore`. Both stores and their unified source bundle passed Rust 1.81 tests, strict Clippy, locked release build, and independent published-evidence verification in workflow `48999160946`.



See `CIPC204C-NATIVE-FULL-STREAM-REPLAY-ACCEPTANCE-SPEC.md` for the accepted run, artifact hashes, manifest verification, exact serialized inventory, and remaining capacity limits. Native ZIP-level authentication of the outer CIPC59 archive and any capacity beyond the tested finite payload set remain outside this acceptance.

## Address-to-payload binding

The native path now resolves each registered five-bit address through the nine source-bank rows, applies its C3 orientation, recomputes all four region counts, verifies the source witness mapping, and checks the resulting canonical descriptor digest against the 27-row descriptor fixture. The 4,096-record archived orbit replay now calls this resolver for every address, so it checks more than address range and metadata.

The resolver deliberately does not assume that a relabelled source witness is the numerically first satisfying assignment in the transformed descriptor. It preserves the mapped source witness and independently verifies both that witness and the transformed descriptor's own first witness. The two are valid witnesses but need not be equal.
