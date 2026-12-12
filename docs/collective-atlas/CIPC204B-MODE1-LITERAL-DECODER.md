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

## Limits of this checkpoint

The escape test replays an authentic prefix of `escape_1.bin`, not the complete 4,096-record escape stream. The packet decoder returns either a registered bank address or a literal clause payload; it does not yet compile literal descriptors into source-derived counts and witnesses, nor does it implement a persistent resident payload store. Full CIPC58/CIPC59 ZIP-byte authentication in native Rust also remains outstanding.

Acceptance remains conditional on Rust 1.81 tests, strict Clippy, locked release build, and independent workflow replay. The test packet encoder uses an explicit byte dereference and an explicit signed 32-bit clause type so the fixture builder remains type-clear under Rust 1.81.


## Address-to-payload binding

The native path now resolves each registered five-bit address through the nine source-bank rows, applies its C3 orientation, recomputes all four region counts, verifies the source witness mapping, and checks the resulting canonical descriptor digest against the 27-row descriptor fixture. The 4,096-record archived orbit replay now calls this resolver for every address, so it checks more than address range and metadata.

The resolver deliberately does not assume that a relabelled source witness is the numerically first satisfying assignment in the transformed descriptor. It preserves the mapped source witness and independently verifies both that witness and the transformed descriptor's own first witness. The two are valid witnesses but need not be equal.
