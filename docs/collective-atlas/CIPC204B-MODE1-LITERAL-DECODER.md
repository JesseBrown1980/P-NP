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

The synthetic literal test exercises the escape grammar but is not a full replay of the archived `escape_1.bin` stream. The packet decoder returns either a registered bank address or a literal clause payload; it does not yet compile literal descriptors into source-derived counts and witnesses, nor does it implement a persistent resident payload store. Full CIPC58/CIPC59 ZIP-byte authentication in native Rust also remains outstanding.

Acceptance remains conditional on Rust 1.81 tests, strict Clippy, locked release build, and independent workflow replay. The test packet encoder uses an explicit byte dereference and an explicit signed 32-bit clause type so the fixture builder remains type-clear under Rust 1.81.
