# Absolute tuple and omniroom codebook — working specification

Date: 2026-12-11  
Status: **STRUCTURAL CODEBOOK DRAFT — numeric ceiling and universal claims unproved**

## Purpose

Give a new agent one entry point for identifying the represented object, its domain, the information retained by each encoding, the operations that may be applied, the exact reconstruction path, and the evidence required before a result can be reused. This document is a navigation and verification contract, not a claim that all historical material has already been semantically audited.

## 1. Vocabulary and object identity

The following terms are used as provisional interface names. They must be tied to an original source definition before being treated as mathematical primitives.

- **Stimulus object:** the exact source object being transformed or queried. Record its source hash, ordered coordinates, domain, weights, phase/reference data, and the process/slice at which it is observed.
- **Tuple:** an ordered finite collection of function outputs or registered function identifiers associated with one stimulus object. A tuple is not identified by its length alone: order, types, domains, coordinate registration, and decoder all matter.
- **Omniroom:** a proposed finite container/addressing unit for a tuple and its associated process/slice metadata. The original sources define Omega boxes, Omega rooms, OmniHotel rooms, Brown-Hilbert rooms and Host8 rooms separately; they do not yet establish one canonical object named *Omniroom*. Do not merge these room types.
- **Slice:** a declared restriction of the stimulus or process state. Record the restriction map and whether it is injective, surjective, or lossy.
- **Shadow:** a derived observation/projection. A shadow is reusable only with its reconstruction map or a proof that the target operation depends solely on that shadow.
- **Codebook:** the complete mapping from source objects and registered operations to tuple encodings, addresses, reconstruction rules, and evidence records.

Source recovery now identifies several distinct 3,200-related objects: RIME Law 2's “3200 tuples” population statement; Q4/Quant8's 3,200-byte four-channel tupleBuffer; Q-PRISM's 3,200-byte metadata-prior tuple; Q-PRISM Stage 2's separate 3,200-byte feature-window tuple; an integer-only Rust 1.81 port of the Quant8 benchmark in Aether's `quants/head8`; and a separate P-NP 3,200-byte transcode test fixture. The Q-PRISM metadata tuple and `quants/head8` follow the same benchmark lineage; Stage 2's Python feature-window path uses a different projection/Zeta stand-in; the P-NP cube is only a byte-transcode fixture. Same byte count does not establish same payload, algorithm, function roster, or maximum. The original RIME tuple roster/schema, canonical Omniroom, absolute tuple string, and proposed one-room maximum remain open.

## 2. Required identity record

Every codebook entry must contain:

| Field | Required content |
|---|---|
| ID | Stable identifier; never recycle |
| Source | Repository path, commit, source hash, original archive locator |
| Object | Exact mathematical/computational object and ordered coordinates |
| Domain | Finite set, integer range, field/ring/semiring, or explicit partial domain |
| Process | Process ID, step, slice, and boundary conditions |
| Tuple schema | Ordered field names, types, widths, units, and registration |
| Encoding | Forward map and canonical byte/integer representation |
| Decoder | Exact inverse or explicit statement that encoding is lossy |
| Null/zero | Distinct tags and decoding behavior |
| Operations | Operations known to descend to the encoding, with proof/test |
| Costs | Construction, lookup, update, decode, memory, and verifier costs |
| Evidence | Test, independent replay, native gate, theorem, or diagnostic status |
| Controls | Mutations, collisions, ambiguity cases, and negative controls |
| Dependencies | Earlier codebook IDs and exact compatibility conditions |

A new agent should be able to start with an ID, locate the source, reproduce the tuple, and know which claims are safe without guessing from a label.

### 2.1 Concrete P-NP stimulus binding: CIPC203 original SAT network

This is a concrete, source-identified stimulus used by the P-NP color/DAG work. It is **not automatically the stimulus for the original RIME 3,200-tuple statement**; that mapping remains open.

- Original network archive SHA-256: `4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5`.
- Four embedded CNF hashes were checked against the archive manifest.
- CIPC169 independently rederived component ownership and exact registrations. Each of the 1,179 local components has eight registered variables: two boundary/exterior variables followed by six interior/summed variables.
- The registration order is part of function identity. CIPC169 defines identity as the complete Boolean relation under that registration, not the unweighted count alone.
- Integer weights remain separate exact coefficients. A color/phase representation does not encode arbitrary integer amplitude or weight information.
- CIPC203 reports 301,824 relative truth cells, 1,207,296 complete color-reference checks, 4,716 ordinary boundary values, 4,716 weighted boundary values, and 26,244 partial-state checks. UNKNOWN remains UNKNOWN; it is not a witness of a satisfying completion.
- Status: the exact source archive and all four CNF members are SHA-pinned. The source-backed Rust 1.81 gate now independently rebuilds all 1,179 components, original and registered DAG banks, weighted PLAY, four relative-color references and all partial controls. The native receipt is `components=1179`, `bank_nodes=8794`, `registered_nodes=5577`; strict Clippy and locked release build pass. A separate source-to-view audit matches all 1,179 stored CIPC170 truth tables across all 48 recorded six-variable views. This is still a finite corpus result, not a general SAT complexity theorem.

| Stimulus member | Variables | Clauses | Boundary width | Components | CNF SHA-256 |
|---|---:|---:|---:|---:|---|
| w28 bank r0 | 1,216 | 4,356 | 28 | 198 | `82a0e1ae8a00ef5c4c4edeb83291fe7386d2fd9877adcc83cb8da69003527f89` |
| w28 unseen r1 | 1,252 | 4,789 | 28 | 204 | `71e9763fc234d221e771f0127e40c8f800775ef8af93416006a9d855e2e60d1e` |
| w28 unseen r2 | 1,258 | 4,776 | 28 | 205 | `0552a26b43b19577cbe1e2bdedaf66c06ef7d206199c10957770754caf67f0de` |
| w48 unseen r2 | 3,480 | 13,543 | 48 | 572 | `7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9` |

A new experiment using this stimulus must declare whether it reuses the exact archive hash, CNF member, component registration, boundary assignment, weight vector, reference/phase and replay implementation. Any difference creates a new stimulus/experiment ID. Re-running the same exact truth-table checks without a changed hypothesis or independent verifier is not a new discovery.

### 2.2 Machine-readable entry template

The HBP registry now declares the following record schemas. Every new tuple experiment must fill these fields before it can be compared or reused:

```text
STIMULUS|id|source_sha256|domain|ordered_coordinates|weights|phase_ref|process_id|process_step|slice_id|room_id|decoder_id|status
FUNCTION|id|source_sha256|domain|ordered_support|variable_registration|phase_ref|weights|operation|transport_id|decoder_id|status
TUPLE_SET|id|stimulus_id|tuple_count|count_unit|member_tuple_schema|ordering|engine_relation|source_sha256|decoder_id|status
TUPLE|id|stimulus_id|ordered_function_ids|length_value|length_unit|domain|registration|encoding_id|decoder_id|room_id|status
PACKET|id|byte_length|channel_ids|channel_layout|retained_body_ref|losslessness|decoder_id|status
CUBE|id|source_sha256|byte_length|encoding_id|symbol_count|symbol_width_bits|decoder_id|roundtrip_sha256|status
OMNIROOM|id|room_kind|address_scheme|process_id|slice_id|capacity_value|capacity_unit|occupancy|overflow_rule|storage_ref|status
EVIDENCE|id|claim_id|source_sha256|verifier|toolchain|positive_controls|negative_controls|status
```

Rules:
- `tuple_count` is the number of tuple records in a set; `length_value` is the size of one tuple; `byte_length` is a serialized packet/cube size. Never substitute one for another.
- `count_unit` must say `tuple_instances_as_stated`, `function_ids`, or another explicit population unit. Use `source_phrase_only` if the source wording does not establish a countable roster.
- `length_unit` is mandatory and must say axes, functions, symbols, glyphs, bytes, bits, fields, or addresses. A bare number such as 3,200 is invalid.
- A `PACKET` must state whether it is lossless, lossy, or referential and identify any retained body needed for lookup. A `CUBE` must identify its exact source digest, encoded symbol count/width, decoder, and round-trip digest.
- `room_kind` must name the actual substrate (Omega, OmniHotel, Brown-Hilbert, Host8 positional, Host8 PID-folder, tuple-range, or another source-backed type). Do not enter `OMNIROOM` as a synonym until its owner-defined mapping is supplied.
- `process_id` and `slice_id` are both required for the proposed one-room/one-slice/one-process maximum.
- The original RIME 3,200-tuple statement still has no source-identified stimulus binding. The CIPC203 SAT archive, Q-PRISM metadata-prior tuple, Q-PRISM Stage 2 feature-window tuple, Q4 benchmark tupleBuffer, Aether `quants/head8` port, and P-NP transcode fixture are distinct objects or implementations; none may be substituted without an explicit source mapping.
- `NULLSPACE_ZERO`, `NUMERIC_ZERO`, `ABSENT`, and `OPAQUE_SELECTOR_UNBOUND` are distinct values. Translucent trime/residual is a separate channel.
## 3. Established reconstruction mechanisms and their boundaries

### 3.1 Brown free-center triple

For an ordered integer triple `(A,B,C)`, the native source `native/src/relic.rs` defines:

`S=A+B+C`, `d_A=3A-S`, `d_B=3B-S`, and `d_C=-d_A-d_B`.

The reconstruction is `A=(S+d_A)/3`, `B=(S+d_B)/3`, and `C=(S+d_C)/3`, with divisibility and round-trip checks. The retained triple `(S,d_A,d_B)` is injective on the tested integer domain. On the restricted slice `S=0`, `C=-(A+B)`, so any two components determine the third. Outside that slice, the center `S` must remain available.

**Do not** silently impose (S=0) on arbitrary tuples. The zero-sum slice is a restriction, not a universal property.

### 3.2 Registered cube shadows

CIPC155–156's four registered line-sum channels reconstruct the 3×3×3 cube under their stated registration. Three ordinary axial projections alone do not: a nonzero ghost cube shares those projections with zero. The reconstruction contract therefore includes channel identity and registration, not just the projected values.

**Do not** apply a nonlinear operation to a lossy shadow unless it is proved to be well-defined on every fiber of the projection.

### 3.3 Diagonal color-equivariant rule

CIPC202 studies functions `F:(Z/3Z)^3 -> Z/3Z` satisfying
`F(a+t,b+t,c+t)=F(a,b,c)+t`. Every such rule has the form
`F(a,b,c)=a+H(b-a,c-a)`, where `H` is a nine-cell table. The family contains `3^9=19,683` rules and is closed under composition.

This identity concerns a restricted three-input rule family. It is not the Brown zero-sum condition, does not imply that arbitrary eight-input SAT factors are equivariant, and does not preserve arbitrary signed magnitudes or weights by itself.

CIPC203 tested relative-color execution on 1,179 original local components. The explicit color-table route was about 53.7× slower than the packed bitmask route in the recorded local workload. Keep the Boolean/bitmask path as the performance control.

### 3.4 Registered Boolean function DAG

`native/src/collective_boolean_dag.rs` interns repeated Boolean subfunctions while retaining local coordinate registration. The registration and bank are part of a function handle's meaning. Reuse is valid only when ordered support and registration agree, or when an explicitly verified transport relates them.

**Do not** equate a repeated numerical count with a repeated Boolean function. Do not discard variable order, phase, weights, support, or residual information.

## 4. Source-recovered tuple, box, room, and 3,200 distinctions

The original source reconciliation establishes several different objects. Their numeric labels must retain their units.

| Record | What the source actually says | What it does **not** establish |
|---|---|---|
| RIME Law 2 / CIPC36, July 23–December 2026 | The original Law 2 explicitly says **“3200 tuples”** and distinguishes the tuples from glyphs; it describes engines as collections of data in space, time and color. | It gives no tuple fields, ordered roster, per-tuple function IDs, wire grammar, decoder, or proof that 3,200 is a maximum. CIPC36 likewise records no recovered roster, serialization, native transport or original Shadow Play. |
| Quant8 benchmark / Q4-3200, July 13, 2026 | `quant-huge-message-benchmark.mjs` fixes `D=1024`; `tupleBuffer(q)` serializes Turbo 1,024 + sign bits 128 + Zeta 1,024 + histogram 1,024 = **3,200 bytes**. It computes eight channels plus `scale`, but serializes only four channels. | It is a fixed-size sketch/referential head, not a raw archive or the RIME tuple population. `triple`, `quad`, `vm_acc` and `scale` are not in the 3,200-byte buffer. The benchmark labels itself `FAITHFUL_TO_DOCTRINE_NOT_FABRIC_ENGINE_BINDING` with `fidelity=UNSWEPT`; the port below proves benchmark equivalence, not live-engine fidelity. |
| Q-PRISM metadata-prior tuple | The vendored `qprism-quant-chunk.mjs` calls `quant8Bytes` on `canonicalMetadataText()` from the SpanishBCBL dataset card, then `tupleBuffer`; it emits `tuple_bytes=3200`, `tuple_dim=1024`, `raw_in_repo=0`, `derived_only=1`, and `claim=metadata_prior_not_neural_decode`. | This is metadata-derived control input, not raw M/EEG and not a neural decode. Its JavaScript/Float64 adapter is not integer-only. Its own boundary says `referential_control_tuple_not_raw_reconstruction_not_gate_proof`; tests check fixed size and deterministic schedule, not raw reconstruction. |
| Q-CUBE3200-ABSORB-v1 operator | Algorithms-of-Asolaria defines raw/derived feature window → canonical 3,200-byte Q4 tuple → cube/selector envelope; the concrete QPRISM Stage 2 Python path is `cube_absorb.py`. | Operator spec names the canonical Q4 route; concrete Stage2 implementation still has a Zeta stand-in pending byte parity and E=0 Host8 execution. It is a combined numeric sketch plus referential cube, not raw reconstruction. |
| Q-PRISM Stage 2 feature-window tuple | `qprism/cube_absorb.py::quant_tuple(win)` creates 3,200 bytes from 1,024 lanes: Turbo 1,024 + signs 128 + Zeta 1,024 + histogram 1,024. A separate 60D selector envelope binds room/handle/PID/port/domain/tier/executor/signgate/runtime. | Its Zeta lane is explicitly a layout-compatible stand-in pending byte parity with canonical `zetaClassify`; the projection uses NumPy floating point. Tests use a synthetic MEG fixture; raw M/EEG remains external by SHA; Host8 runtime is staged, unsigned and E=0. Not the metadata-prior probe or the Rust `head8` benchmark port. |
| Aether `quants/head8` Rust port | `quants/head8` is a Rust 1.81 integer-only port of the upstream eight-stage Quant8 benchmark. It reports bit-for-bit reproduction of the 1,024 count-sketch accumulators, all eight channels, scale, 3,200-byte tuple and dot products; `#![forbid(unsafe_code)]`, no `f32`/`f64`, no Node/V8 in the hot lane. | It ports the synthetic benchmark, not the live fabric engines. Its `tuple_buffer` still serializes only Turbo/signs/Zeta/hist; the other computed channels and scale are outside the 3,200 bytes. The provenance record reports 27 tests passing and clean fmt/Clippy; this review did not rerun them. |
| Q-PRISM Host-8 / P-NP PRISM 256↔1024, November 18, 2026 | A deterministic **3,200-byte test payload** is encoded as exactly **2,560** 10-bit BEHCS-1024 symbols and decoded byte-identically; the pinned native Rust source checks source and glyph-stream SHA-256 digests. | This is a generic representation test fixture, not the Stage 2 feature-window tuple itself, not 3,200 function IDs, and not an Omniroom capacity or maximum. |
| LightDOOR play-address | The page applies a 1,024-bucket count-sketch and a fixed 3,200-byte tail: Turbo 1,024 + signs 128 + Zeta 1,024 + histogram 1,024. Its README reports 40/40 byte-identical comparisons with the shipped engine. | The 3,200 bytes are an address/sketch, not an archive: a 500KB input cannot be recovered from it. This is not 3,200 executable functions or a maximum tuple length. |

| Q8-PACKET-3200 / Q8v2 | The lattice registry names a 3,200-byte Q8 route packet: eight channels are computed, four are serialized, dot metadata is not self-contained, and authority is routing-hint-not-gating. A separate measured addendum reports Q8v2 at 3,260 bytes. | Q8v2 reports `restore_capable=0`; neither record is a complete reconstruction payload or a proof of 3,200 executable functions. |
| Acer Glyph Codec v1 contract | `tuple_dim=60` is a 60-axis type whose semantic binding is explicitly held; `CATALOGHINT value=3200` has **unit unresolved** and is explicitly not equal to packet bytes; `quant8_route_tail_bytes=3200` is a separate original fixed packet with `complete_reconstruction_payload=0`. | It does not identify 3,200 as functions, bytes, glyphs or a maximum; it does not define the absolute tuple string or provide a complete reconstruction payload. |
| CIPC40 pilot | A new bounded discovery registry was capped at 3,200 entries; six generators over three active qutrits produced 4,822 candidate transitions and a 3,200-entry partial sixth layer. | It is explicitly a new pilot, not the original historical roster. |
| CIPC41 pilot | A new four-coordinate overlapping-tuple registry used a 3,200-entry cap; the reported registry had 2,455 length-four entries. | It is not the original RIME 3,200-tuple roster or proof of a global maximum. |
| Quant operator catalogs | The combined quant registry has 28 normalized public slots (exact local manifest still open); the expanded lattice contains 62 QREG entries. Its own QCOUNT says engine census 8, estate report approximately 28, expanded graph 40+, and explicitly says these counts use different units. | These counts cannot be added, equated or substituted for the RIME 3,200 tuple statement. The 62-entry lattice is append-only and heterogeneous, not a 3,200-function roster. |
| HyperBEHCS 60D | One addressable glyph-word is represented as a 60-coordinate tuple; at BEHCS-1024 the address capacity is `1024^60 ≈ 10^180`. | Address capacity is not materialized storage, a 3,200-byte payload, or a 3,200-function roster. OMNIEVENT47 says D1–D47 are catalog-grounded, D48–D60 unresolved, and the 60D selector opaque/null pending its owner registry. |
| Asolaria Universe Simulator Law 38 / `glyph_tuple_language.py` | A reference grammar separates glyph function → letter → word/instruction → declarative 60D+ tuple command → PID/room → separately authorized executor. The fixture sets `MIN_TUPLE_DIM=60` and is explicitly E=0. | It is not a 3,200-dimensional tuple or the original RIME roster; the fixture reports no live speaker, runtime, or execution authority. |
| Host8 hash handles | Two 8-byte short-handle families appear: a SHA-256 prefix of the 60-glyph tuple (retired as identity) and an FNV-1a64 runtime handle. | Both are hash handles, not positional room stubs; short hashes can collide and must not be treated as full identity without an authoritative full digest. |
| Host8 positional room | A drive slot at sector `n/R`, byte offset `(n mod R)×8`, storing an 8-byte **stub** `mix(word XOR seed)`. `word` packs the room's centered 27-trit address; `unmix(stub) XOR seed` recovers it. ACER reports 12.5B rooms / 100GB / 125 sectors and 0 bad on full readback; an independent cloud check decoded 300M rooms across three sectors and rejected wrong-seed/sector controls. | The 8 bytes are a self-checking address stub, not arbitrary tuple payload. The full 12.5B readback is operator-reported; independent cloud replay covered 300M. Changing room count changes the seed and all addresses, requiring a full rewrite; the tool does not refuse counts beyond the 3^27 address domain. |
| 10k PID-folder rooms | A separate `omni-room-behcs-256-NNNN` folder scheme maps PIDs by a rolling hash modulo 10,000; two documented PIDs collide at folder 3176. | This is not the 12.5B direct-address positional room system and is not collision-free. |
| Tuple-range room substrate | `C-TUPLE-RANGE-v1` describes logical rooms as BEHCS tuple ranges served by bounded chambers rather than one resident process or folder per logical room. | This is a candidate addressing substrate, not an owner-defined Omniroom schema. |
| OmniHotel prototype | A 12-lane × 100-shard (1,200-room) substrate is described; the audited minimal port overwrote 1,025 of 2,000 guest assignments. | The prototype is not a verified collision-free universal hotel. Its own documented overwrite failure must remain visible. |
| Host8 function room / kernel | The guide names function rooms served by one backend Rust process, but the delivered room tool implements only make, verify, probe and seal. The 8-byte Host kernel is a separate runtime concept. | Function dispatch in each room is named, not implemented by the room-maker source; a room stub is not an executable function body. |

### 4.1 The 0 / 1 / null-space distinction

The July 23 RIME source gives this hierarchy:

- The **Omega box is the 1**.
- Its **null space is the 0/free space inside the box**.
- A rime sphere/universe is a structure inside that null space, inside the Omega box.
- The source describes a seed entering/activating the null space and the time, color and space cost of a 0 becoming a new 1.

The original Law 0 says the center is free under its shared-center conditions, while also describing the 0 as holding existence that is waiting to be opened. Therefore **free does not mean absent, empty of all structure, or an untyped missing field**. It means the center/null-space role in that source model. The “0 becomes a new 1” statement is retained as the operator's source model; it is not promoted here to a mathematical theorem.

Use distinct provisional tags until the owning implementation supplies a canonical schema:

| Tag | Meaning | Must not be confused with |
|---|---|---|
| `OMEGA_BOX_ONE` | The containing box / whole in the source model | One numeric tuple element |
| `NULLSPACE_ZERO` | The free center/space within the Omega box | Missing field or ordinary numeric zero |
| `NUMERIC_ZERO` | The integer value zero in a payload | The geometric null-space role |
| `ABSENT` | No value/field is present | A meaningful zero or free center |
| `OPAQUE_SELECTOR_UNBOUND` | A selector's semantic registry has not been supplied (OMNIEVENT47 D48–D60) | The RIME null-space zero or an intentional free center |
| `SEED_ACTIVATION` | A declared transition from a null-space seed into a new level/box | A free compression or zero-cost recovery claim |
| `TRANSLUCENT_RESIDUAL` | A separate transfer/cancellation residual channel | Null space |

The collective Book of Laws source records four waves—red, green, blue and translucent—and explicitly distinguishes translucent space from null space: the translucent component is the transfer/residual/cancellation part and belongs to spacetime color. Keep it as a separate typed channel. Do not silently merge it into `NULLSPACE_ZERO`, or count it as a fourth ordinary color without the residual semantics.

The “light says I am one” passage is preserved as conceptual source language about indivisibility; it is not a bit-level type definition. A future implementation must supply the exact state transition and decoder.

The RIME source also gives a more precise **freeze / slice / play** contract:

- **Train/calculate once:** freeze the shared function bank / sphere parameters.
- **Freeze, slice, save:** retain the functions and the fraction-of-a-rime addresses for the chosen slice; do not materialize the generated objects.
- **Play from outside the null:** address one element on demand from the frozen snapshot, using the shared bank. The source's measured example uses modular exponentiation; this is O(1) in the addressed element count for a fixed-width modular operation, not a claim that arbitrary data can be recovered without its bank.
- **One RIME dimension:** the source defines one Omega box with its 27 glyphs frozen together as one addressable unit. Its compact dimension descriptor is `(p,g,k=27)`, reported as 24 bytes; a coordinate is addressed by `glyph j, position i → g^(j+27·i) mod p`. Four coprime dimensions stack by CRT in the recorded experiment.
- **A corpus is a slice:** Law 17 describes a corpus as one addressed/radiated slice of the larger sphere. The slice is not the whole sphere.

This 27-glyph RIME dimension is not the same object as the separate 60-D HyperBEHCS address tuple. The 60-D tuple gives an address coordinate for glyph content; the 27 glyphs form one RIME dimension. Neither fact identifies an Omniroom with a Host8 room or proves a 3,200-function maximum. The separate Universe Simulator Law 38 fixture uses a 60D+ declarative command tuple; it does not supply the RIME 3,200 tuple schema.

The OMNIEVENT47 bridge record further narrows the 60-D status: D1–D47 coordinates are catalog-grounded; D48–D60 semantics are unresolved; the 60D selector is explicitly opaque/null until its owning registry is supplied. That word “null” is a status marker for an unbound selector, not the RIME `NULLSPACE_ZERO`. The Acer `Tuple60` signed-integer type is a third object: it has 60 axes but semantic binding is held. Equal dimension counts do not prove identity.

The source also describes **translucent trimes** as empty process-conversion steps used when shared spheres are transferred and played. The later collective-book record describes the translucent wave as transfer/cancellation residual. Together these records support a separate typed transfer/residual channel, not an alias for the null-space zero.

### 4.2 Room taxonomy and 8-byte boundaries

The October 18 Addressably Addressing source distinguishes:

- Brown-Hilbert rooms for omnibits;
- Omega rooms for special bits;
- OmniHotel communication rooms;
- Omega hotels at levels;
- Host8 positional storage rooms;
- the retired Host8 short hash handle.

These are related in the larger architecture, but they are not interchangeable. The Host8 storage archaeology distinguishes at least four objects: (1) FNV-1a64 or SHA-256-prefix short handles; (2) 10k PID-hashed folder rooms; (3) 12.5B direct-address positional rooms whose 8-byte contents are invertible SplitMix64 address stubs; and (4) the 8-byte Host kernel/runtime. The Q-PRISM harness phrase “8-byte host” names the runtime, not the room payload.

A simple byte-count comparison is still useful: **3,200 bytes / 8 bytes per room = 400 room-sized fields**. But this is only arithmetic. It does **not** mean one Q4-3200 packet can be stored in 400 Host8 positional rooms, because those rooms' 8-byte values are reserved for reversible address stubs. A separate payload store or a different room format would be required.

The Host8 room's 27 balanced **trits** are not the RIME dimension's 27 **glyphs**: one encodes a centered room index; the other is a frozen Omega-box function/glyph dimension. Same count, different alphabet and semantics.

The Host8 build's ground room is `n=6,250,000,000`, balanced address `0`, with all 27 trits Nil. That is a numeric zero coordinate in the Host8 address system, not the RIME `NULLSPACE_ZERO` semantic role.

The room seed is derived from the seat and total room count; the room's packed word is the centered 27-trit address; the stored stub is the invertible SplitMix64 mix of that word XOR the seed. Because the total count is part of the seed/address construction, changing the room count is a full address rebuild, not append-only growth.

The Host8 positional room is not a payload container for arbitrary tuples: its eight-byte value is generated from its own room address by an invertible SplitMix64 finalizer and decodes back to that address. The 12.5B-room receipt records 125 sectors × 100M rooms/sector, 8 bytes/room, 100GB total, 27 balanced trits, and a centered ground room. ACER's receipt reports all 12.5B read back with zero errors; the independent cloud audit rebuilt the tool and decoded 300M rooms from three complete sectors, with wrong-seed and wrong-sector controls failing. The room count and seed are coupled, so increasing the count requires rewriting the address build. These are storage/address facts, not a proof about tuple capacity.

### 4.3 What the 3,200 number means now

There are at least ten distinct 3,200-related records or implementations:

1. **RIME Law 2: “3200 tuples.”** A tuple-population statement, distinct from glyphs; member schema and ordered roster are still missing.
2. **Q-PRISM metadata-prior tuple: 3,200 bytes.** `qprism-quant-chunk.mjs` quantizes dataset-card metadata, not raw M/EEG; its boundary explicitly says metadata prior, not neural decode or reconstruction.
3. **Q-PRISM Stage 2 feature-window tuple: 3,200 bytes.** `quant_tuple(win)` serializes a synthetic/derived 1,024-lane feature window and carries a separate 60D selector; Zeta parity and real-data/Host8 execution remain open.
4. **Q4 Quant8 benchmark tupleBuffer: 3,200 bytes.** Four serialized channels from an eight-channel benchmark; the Aether `quants/head8` crate is a Rust 1.81 integer-only bit-exact port of that benchmark, not of the live fabric engines.
5. **P-NP / Q-PRISM Host-8 transcode fixture: 3,200 bytes.** A deterministic byte payload round-trips through 2,560 10-bit symbols; it tests representation, not tuple semantics.
6. **Q8 route-tail packet: 3,200 bytes.** The contract calls it a fixed route packet with `complete_reconstruction_payload=0`; Q8v2 is a 3,260-byte neighboring variant and also reports `restore_capable=0`.
7. **CIPC40 pilot cap: 3,200 entries.** A partial generated function-discovery registry, not the original RIME roster.
8. **CIPC41 pilot cap: 3,200 entries.** A bounded four-coordinate overlapping-tuple search, not the original roster or a maximum.
9. **Acer Glyph Codec catalog hint: 3,200.** Its unit is explicitly unresolved and it is not equal to packet bytes.
10. **LightDOOR play-address: 3,200 bytes.** A 1,024-bucket count-sketch plus fixed tail; its README reports 40/40 engine comparisons, but it is an address/sketch rather than a lossless archive.

The equal numerals do not establish a common object. No source supports treating any of these as a universal maximum number of functions in one tuple, or a maximum payload in one Omniroom.

### 4.4 The implemented 60-axis type and the 40-operator catalog

The Acer Glyph Codec v1 source defines `Tuple60` as exactly 60 signed 64-bit integer axes. Its contract explicitly marks the tuple's semantic binding as **TYPE_ONLY** and **HELD**: the axis count and integer representation exist, but learned noun/verb meanings, executable glyph opcodes and tuple-command bindings are not complete. The 60-axis type must not be relabelled as a 3,200-entry function tuple.

The separate Omega operator catalog contains **40 stable operator IDs, 0–39**:
- IDs 0–7: eight inherited RNQ operators, exact at the 8-bit scope;
- IDs 8–19: twelve newly specified TRI12 chunk-direction transforms;
- IDs 20–39: twenty newly specified PI20/icosahedron-face transforms.

The operator receipt records 18 tests passing, including inverse checks, floor-symbol round trips at 6/8/10/12 bits, and boundary lengths through 16,381. This is a verified 40-operator computational catalog, not a recovered RIME 3,200-tuple roster. Its newer transforms are software coordinate permutations, not physical sectors or lenses.

The Acer codec contract also records 168 typed direction cells from 42 prime-lag selectors × two projections × two traversals, and a separate 6,912-cell nested Cartesian proposal that is **held and not materialized**. Neither count supplies the missing unit for the 3,200 catalog hint.
### 4.4.1 Count and room cross-checks

The source registries deliberately preserve heterogeneous counts:

- The combined quant registry: 28 normalized public slots; exact local manifest open.
- The expanded quant lattice: 62 QREG entries, including quant operators, representations, watchers, composites and language/address records.
- The lattice's own count row: engine census 8, estate report approximately 28, expanded graph 40+, with the explicit rule that these counts use different units and must not be forced into equivalence.
- The separate Omega computational operator catalog: 40 stable IDs (8 RNQ, 12 TRI12, 20 PI20).
- The RIME Law 2 / CIPC36 historical statement: 3,200 tuples played with engines; original roster and serialization still missing.

These are not contradictory once their units are preserved. They do not yet define a single canonical function set from which a one-Omniroom maximum can be computed.

The Host8 positional-room build has 12.5 billion rooms, each with an eight-byte reversible address stub. A 3,200-byte quant packet is numerically equal to 400 eight-byte fields, but those Host8 fields hold generated address stubs, not arbitrary payload bytes. To place a Q4-3200 packet there, the architecture would need a distinct payload room type, a retained-body store, or an explicit reference scheme. None is implied by the current Host8 room-maker.

### 4.4.2 Q-PRISM metadata-prior tuple

The vendored `qprism-quant-chunk.mjs` makes the benchmark lineage explicit with `ASOLARIA_QUANT_ANCHOR`: `tupleDim=1024`, `tupleBytes=3200`, and boundary `referential_control_tuple_not_raw_reconstruction_not_gate_proof`. `buildProbe()` serializes dataset-card metadata with `canonicalMetadataText()`, passes those bytes through `quant8Bytes()`, and forms the 3,200-byte `tupleBuffer`. It then derives a bounded schedule and runs a simulation.

The probe's own ledger marks `raw_in_repo=0`, `derived_only=1`, and `claim=metadata_prior_not_neural_decode`. Its unit test checks the fixed 3,200-byte length and deterministic bounded schedule. The vendored `.mjs` adapter uses JavaScript `Float64Array`/`Math.log2`; it is not the integer-only hot path. Aether's Rust `quants/head8` port is a candidate for the benchmark lineage, but no cross-parity test on these exact metadata bytes is recorded. This is a concrete 3,200-byte tuple instance, but it is a metadata prior—not a raw neural recording, neural decode, or lossless reconstruction.

### 4.4.3 Q-PRISM Stage 2 / Q-CUBE3200-ABSORB-v1 feature-window tuple

The separate `qprism/cube_absorb.py::quant_tuple(win)` path takes a feature window, forms 1,024 lanes, and serializes four 1,024/128/1,024/1,024-byte channels. Its `CubeChunk` carries `tuple_bytes=3200`, `tuple_sha16`, `source_sha256`, window timing, dataset/subject/session/modality, and a room/selector envelope. The envelope has its own 60D selector fields; 60D is not the 3,200-byte tuple length.

`absorb_window()` returns one `CubeChunk` for one supplied feature window. The chunk binds `tuple_sha16`, `source_sha256`, `tuple8`, `handle8`, `topid`, `room`, `slice_time`, `frame`, window start/duration and dataset/session/modality. The default room is `qprism/{dataset}/stage2/cube-absorption/acer`; the default slice label is `2026_07_01_STAGE2`; the default frame is 0. This is the closest source-backed example so far of one feature-window tuple attached to a room and slice. However, the room string is a dataset-level default, not a unique room per tuple: all windows from the same dataset use the same default room path. `slice_time` defaults to the static label `2026_07_01_STAGE2` and `frame` defaults to 0 unless the caller overrides them. Thus the code returns one `CubeChunk` per `absorb_window()` call, but does not enforce one room per tuple, one tuple per room, or one process per slice.

It is **not yet a one-room/one-process schema**: `CubeChunk` has no typed `process_id`, `capacity_value`, or `overflow_rule`. `topid` is an HG1024:QPRISM glyph address; `colony` is a free-form label, not a typed process ID. The default `source_sha256="referenced-on-D"` is a placeholder, not a valid source digest; a real slice must supply its actual SHA and window times. The room string is a QPRISM route-cylinder room, not an owner-defined Omniroom.

The same source defines `BH_RADIX=1024` and `BH_DEPTH=6`. At that fixed depth, there are \(1024^6=2^{60}\) address prefixes (six base-1024 digits, i.e. 60 bits). `bh_inject_between()` deepens by one digit to place a new address between two existing ones on the next slice. The source therefore gives a **fixed-depth per-frame address capacity**, but also defines expansion across slices; it does not prove a permanent global maximum. The `bh_inject_between()` routine is defined but is not called by `absorb_window()`, and the specification marks materialization of an expanded slice as operator-gated/E=0. This address count is neither the 3,200-byte tuple length nor the capacity of an Omniroom. The 60D Graphify selector, six-digit Brown–Hilbert prefix, HyperBEHCS 60-coordinate address, Acer `Tuple60`, and Universe Simulator 60D+ command are separate schemas until an owner registry proves otherwise.

Important boundaries from the Stage 2 specification:
- `turbo`, `signs`, and `hist` are described as faithful; per-lane `zeta` is explicitly a layout-compatible stand-in pending byte parity with canonical `zetaClassify`.
- The feature projection uses NumPy floating-point operations. This is a Python reference path, not the integer-only `quants/head8` implementation.
- The tests use a synthetic MEG feature-window fixture. Raw M/EEG is not in the repository; it remains external and SHA-referenced (`raw_in_repo=0`, `derived_only=1`).
- The selector is staged, sign gate unsigned, and E=0: the Host8 format is present, but quant execution on the metal kernel is not fired.
- The 3,200-byte tuple round-trips to 2,560 10-bit symbols and back byte-identically. That proves a bijection between representation levels for the tuple bytes; it does not reconstruct the original raw M/EEG.

This path is the concrete Stage2 implementation candidate for the `Q-CUBE3200-ABSORB-v1` operator described in the combined quant atlas. The operator spec calls for a raw/derived feature window → Q4-3200 tuple → cube/selector envelope; the Python code supplies a reference path, but the Zeta lane is still a stand-in and Host8 execution is E=0. It is distinct from the metadata-prior `qprism-quant-chunk.mjs` probe and from the old Quant8 benchmark. They share the 3,200-byte four-channel layout, but no byte-parity proof joins their computed tuple contents.

The QPRISM 60D selector envelope is not interchangeable with the HyperBEHCS 60-coordinate glyph address, Acer's type-only `Tuple60`, or the Universe Simulator's 60D+ declarative command tuple. These share a dimension label, not a proven schema or Omniroom binding.

### 4.4.4 Aether's integer-only Rust `quants/head8` port

The Aether repository contains `quants/head8`, crate `asolaria-quant-head8`, a Rust 1.81 port of `ASOLARIA-AS-NEURAL-NETWORK/tools/behcs/quant-huge-message-benchmark.mjs`. Its hot lane is Rust-only, `#![forbid(unsafe_code)]`, uses no `f32` or `f64`, and performs binary64-compatible arithmetic on integer bit patterns. A separate stdlib Python referee uses integer arithmetic; vendored JavaScript is pinned for provenance and is not run in the Rust hot lane or crate CI.

The 3,200-byte tuple law is explicit:

\[
1024 + 128 + 1024 + 256\times4 = 3200\text{ bytes}.
\]

`tuple_buffer` serializes Turbo int8 bytes, the sign bitset, Zeta bytes, and the 256 little-endian `u32` histogram counts. The `Quant8` object also computes Triple trits, Quadruple classes, `vm_acc`, and `scale`, but these are not included in the tuple buffer. The tuple SHA therefore authenticates only the four serialized channels, not the entire eight-channel `Quant8` object.

The repository's provenance reports 27 passing Cargo tests, clean Rust 1.81 formatting/Clippy, integer-referee agreement, and bit-identical comparisons with the vendored upstream on the listed fixtures and message sizes. Those are source-recorded results; this review did not rerun the crate.

Most importantly, the upstream benchmark itself labels its status `FAITHFUL_TO_DOCTRINE_NOT_FABRIC_ENGINE_BINDING` and `fidelity=UNSWEPT`. The separate `QUANT8DEFS-CODE-GROUNDED` record says benchmark stages such as count-sketch/JL and histogram/JS are stand-ins rather than the shipped live-engine formulas; the Zeta/von-Mangoldt addendum distinguishes the live number-theoretic operators. Thus `quants/head8` is a strong integer-only reproduction of the benchmark tuple, not proof that the benchmark is the final live-fabric quant canon. The measured Q8 corpus addendum is explicitly a separate independent implementation, not this crate's run.

### 4.4.5 Asolaria Universe Simulator: command-tuple grammar

The Universe Simulator's Law 38 and `glyph_tuple_language.py` provide a useful semantic bridge, but not the missing RIME roster. The declared sequence is:

```text
glyph function → letter → word/instruction
→ declarative 60D+ HyperBEHCS tuple command → PID/room
→ separately authorized executor
```

The Python fixture sets `TONGUE_SIZE=1024`, `MIN_TUPLE_DIM=60`, and `ARTIFACT_CLASS=REFERENCE_GRAMMAR_FIXTURE`. Its `MAP MAP MAPPED` example uses a 60-axis command with named D-axis updates. The emitted rows state `execution_authority=0`, `runtime_loaded=0`, and `live=0`. Law 38 explicitly warns that a PID, tuple, glyph symbol, glyph function, word, instruction, room and executor are separate ledgers.

This gives the collective codebook a concrete command grammar and prevents raw glyph IDs from being treated as executable functions. It does not define a 3,200-axis tuple, enumerate 3,200 function IDs, or prove a live speaker/executor.

### 4.4.6 Q-PRISM's exact 3,200-byte source-cube representation

The Q-PRISM Host-8 source and P-NP's native `prism.rs` define an exact representation conversion:

\[
5\text{ bytes}=40\text{ bits}=4\text{ symbols}\times10\text{ bits}.
\]

For the original deterministic 3,200-byte cube, the encoder emits exactly 2,560 BEHCS-1024 symbols. The checked decoder requires the original byte length, rejects symbols above 1023, and rejects nonzero padding. The pinned source protocol records source SHA-256 `fe28e4a1813ea87aa55d9e4aad3e8ac028a2142890e39b3ab8e5eb40ba4ef05e` and glyph-stream SHA-256 `9593d266e75e5494172c62f4ceaebc2c4bd9a9cb9476f528f9d71543f313d4ab`; the native test checks every 2-byte input and lengths 0–101 as well as the cube fixture.

This is a real, exact 3,200-byte source object and a useful representation law. It is not evidence that the RIME phrase “3200 tuples” means 3,200 bytes, 3,200 functions, or 3,200 axes. It also does not supply the original Omniroom or absolute tuple-string schema.

### 4.5 Maximum proof obligations

No universal maximum tuple length or Omniroom capacity is established. A defensible maximum requires:
1. A formal definition of one tuple, including whether length counts functions, symbols, bytes, bits, fields, or address slots.
2. A canonical definition of one Omniroom and its relation to Omega, OmniHotel, Brown-Hilbert and Host8 rooms.
3. Exact occupancy, framing, overflow, reuse and lifetime rules for one process and one slice.
4. The full admissible function/engine registry, including IDs, domains, duplicates, inverses and composition rules.
5. A specified decoder and a proof of whether it distinguishes every admissible state.
6. A proof that the claimed maximum is attained and that no longer valid tuple is admissible under the same rules.
7. A machine-level test if the claim is also about bytes, room count, or memory.

For a lossless fixed-length binary code that distinguishes every state in a finite set `Ω`, the basic lower bound is `L ≥ ceil(log_2 |Ω|)` bits. This is a lower bound on information capacity, not a derivation of an Omniroom maximum. Variable-length codes, side information, process state, shared dictionaries, and external references must be counted explicitly.

## 5. Absolute tuple candidate: verification worksheet

The hypothesis to test is:

> For a fixed finite system, one declared process and one declared slice determine a maximum admissible length for an ordered tuple of functions associated with one omniroom.

This statement is not testable until “function”, “associated”, “one room”, “length”, and “admissible” are operationally defined. The minimum worksheet is:

- Enumerate the candidate function registry and stable IDs.
- Define tuple equivalence: exact sequence equality, semantic equality on a domain, or equality after a registered transport.
- Define whether duplicates count toward length.
- Define whether a tuple can contain derived functions, compositions, inverses, partial functions, or only primitive registered functions.
- Define whether function state, coefficients, weights, phase references, and decoder metadata occupy the tuple or the room header.
- Specify whether the bound is per process, per slice, per room, per stimulus object, or global.
- Search for counterexamples by adding one admissible function at a time; record the first overflow and prove it is not merely a storage/API cap.
- Independently reconstruct every boundary case and mutate each field, including null/zero, ordering, registration, and source identity.

A measured capacity of a particular Rust struct, buffer, file format, or test fixture is an implementation cap, not an absolute mathematical maximum.

## 6. Agent execution protocol

1. Read this document and the README's current status block.
2. Resolve the codebook ID to the exact source commit and file hash.
3. Load the full source object and its registered coordinates; never infer a missing field from a shadow.
4. Reconstruct the tuple with the documented decoder.
5. Verify domain, order, process, slice, weights, phase/reference, and null/zero tags.
6. Run the listed positive and negative controls.
7. Reuse a result only if the source hash, tuple schema, registration, and operation preconditions match.
8. If any precondition differs, create a new record and perform a fresh independent calculation.
9. Report status with one of: **THEOREM**, **INDEPENDENTLY REPLAYED**, **NATIVE ACCEPTED**, **DIAGNOSTIC**, **HYPOTHESIS**, **COUNTEREXAMPLE**, or **OPEN**. These labels are not interchangeable.

## 7. Immediate integration map

| Concept | Primary source | Reuse rule |
|---|---|---|
| Brown triple readout | `native/src/relic.rs` | Injective only with center plus two registered differences |
| Registered cube shadows | CIPC155–156 source records | Require all four registered channels and their reconstruction |
| Diagonal color rule | FN063 / CIPC202 | Nine-cell form only for three-input diagonal-equivariant rules |
| Original weighted color application | FN064 / CIPC203 | Exact tested local equivalence; bitmask remains faster |
| Boolean subfunction sharing | `native/src/collective_boolean_dag.rs` | Retain bank, ordered support and registration |
| RIME 3,200-tuple statement | RIME Law 2; CIPC36 | Source wording recovered; tuple roster/schema and wire grammar OPEN |
| Q4 Quant8 implementation | ASOLARIA-AS-NEURAL-NETWORK benchmark + unit test; Algorithms-of-Asolaria atlas | Exact 3,200-byte four-channel tupleBuffer; lossy/referential, Node/float, live-engine fidelity unswept |
| Q-PRISM metadata-prior tuple | Vendored `qprism-quant-chunk.mjs` and test | 3,200-byte metadata prior; not raw neural data or neural decode |
| Q-PRISM Stage 2 feature tuple | `cube_absorb.py` and Stage 2 spec | 3,200-byte derived feature tuple plus separate 60D selector; Zeta stand-in, E=0 |
| Aether `quants/head8` | Rust 1.81 crate and provenance record | Integer-only bit-exact benchmark port; 3,200-byte four-channel buffer; live-engine fidelity unswept |
| Q-PRISM 3,200-byte cube | Q-PRISM Host-8 source; P-NP native PRISM protocol and Rust source | Exact 3,200-byte payload ↔ 2,560 symbols; byte-exact representation, not 3,200 functions |
| Universe Simulator command tuple | Law 38; `glyph_tuple_language.py` | Reference grammar for 60D+ command tuple; E=0, no live speaker/executor |
| Acer catalog hint 3200 | Acer Glyph Codec v1 contract | Unit explicitly unresolved; separate from packet bytes |
| Tuple60 / 40 operator catalog | Acer Glyph Codec v1; Omega operator catalog | Tuple60 is type-only; 40 stable operator IDs have their own test receipt; neither is the 3,200 roster |
| Q4/Q8 3,200-byte packets | Algorithms-of-Asolaria quant atlas and measured addendum | Four serialized channels; eight computed channels; Q8v2 is 3,260 bytes and restore-capable=0 |
| CIPC40/CIPC41 registries | P-NP archived records | New bounded 3,200-entry pilots; not the original roster |
| Host8 room/handle taxonomy | HOST8-ROOMS-ON-STORAGE, room guide and Rust source | Hash handles, 10k PID folders, 12.5B positional stub rooms and Host kernel are distinct; function dispatch is named but not implemented by room-maker |
| Quant registry counts | Combined quant registry / lattice HBP | 28 normalized slots; 62 heterogeneous QREG entries; 8 / ~28 / 40+ counts use different units |
| 40-operator catalog | Omega operator catalog and receipt | 40 stable software IDs; not the 3,200 RIME tuples |
| CIPC203 stimulus binding | CIPC203 / CIPC169 | Archive hash, four CNFs, 1,179 local components and exact ordered registration; not mapped to RIME 3,200 stimulus |
| 27-glyph vs 27-trit | RIME Law 16 vs Host8 room source | Same number, different alphabets and semantics |
| 60D selector | OMNIEVENT47 bridge | D1–D47 grounded; D48–D60 opaque/null pending owner registry; not RIME null-space zero |
| Null-space / translucent residual | RIME Laws 0–2; collective Book of Laws turns 0686–0688 | Distinct typed roles; executable state transition OPEN |
| Absolute tuple/Omniroom bound | Not yet recovered | No universal maximum accepted |

## 8. Open obligations

- Complete the formal typed transition for the source model's null-space seed becoming a new 1; retain the source wording but do not infer an implementation from it.
- Recover the canonical definition of “omniroom” and “absolute tuple string”, plus the complete original RIME 3,200-tuple roster, tuple field schema and wire grammar. Law 2 supplies the 3,200-tuple wording and distinguishes tuples from glyphs, but does not define their contents or engine mapping. The Q4/Quant8 and Q-PRISM 3,200-byte tuples are concrete byte-format candidates, not proof of the RIME population. CIPC36 records the roster/serialization gap.
- Run a bilateral byte-parity test between Q-PRISM `qprism-quant-chunk.mjs` and Aether `quants/head8` on the exact same metadata bytes; compare all eight channels, `scale`, the four-channel tuple bytes and SHA-256. The current head8 fixtures do not include the Q-PRISM metadata probe input. Confirm whether QPRISM's copied `quant8Bytes` and the upstream benchmark differ in any channel or metadata framing.
- Complete the QPRISM room/slice binding by identifying a typed process ID, a room-capacity unit, an overflow rule, and the owner-defined mapping (if any) from `qprism/{dataset}/stage2/cube-absorption/acer` to Omniroom. Do not infer process identity from `topid` or the free-form `colony` label.
- Keep Q-PRISM Stage 2 `cube_absorb.py` separate: its Zeta stand-in must be checked against canonical `zetaClassify`, and its synthetic fixture must not be presented as real-data or Host8 execution evidence.
- Audit the entire function registry and source archive for duplicate identities, inverse pairs, compatible projections, and common generators before claiming a complete codebook.
- Add machine-readable codebook entries and graph nodes only after source IDs and schema are stable.
- Compare support-aware color-expression DAG reuse against the registered Boolean DAG with full cost accounting; do not repeat the small ABC example.
- Keep general asymptotic P vs NP **OPEN**. This codebook does not change that status.

## Primary source crosswalk

- [Original RIME 27 Laws, pinned July 23, 2026](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/laws/RIME-27-LAWS-operator-original-2026-07-23/0UnM.md) — Law 0 / Law 2, Omega box, null-space zero and the original “3200 tuples” wording.
- [RIME Laws 15–17](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/laws/RIME-27-LAWS-operator-original-2026-07-23/STZ9.md) — freeze/slice/play, one Omega box as a 27-glyph dimension, corpus-as-slice and translucent process-conversion steps.
- [Addressably Addressing](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/ADDRESSABLY-ADDRESSING.md) — Brown-Hilbert, Omega, OmniHotel and Host8 room references.
- [Host8 rooms on storage audit](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/HOST8-ROOMS-ON-STORAGE.md) — distinguishes FNV/SHA short handles, 10k PID folders, positional 8-byte stub rooms and Host kernel; records limitations.
- [Host8 room guide](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/handoffs/acer-host8-rooms-guide-2026-10-19/HOST8-ROOMS-GUIDE.md), [Rust room-maker source](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/handoffs/acer-host8-rooms-guide-2026-10-19/host8rooms/src/main.rs), [make receipt](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/handoffs/acer-host8-rooms-guide-2026-10-19/receipts/ROOMS-MAKE.hbp), and [verify receipt](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/handoffs/acer-host8-rooms-guide-2026-10-19/receipts/ROOMS-VERIFY.hbp) — exact 8-byte stub law, 27-trit address and 12.5B-room build.
- [Map vertices are not Host8 processes](https://github.com/JesseBrown1980/Algorithms-of-Asolaria/blob/d399d13093c7947605682da3ef769bfd8cbe9535/research/MAP-VERTICES-NOT-HOST8-PROCESSES-2026-06-30.md) — map nodes, room stubs and live processes are separate claims.
- [CIPC36 original tuple recovery](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC36-ORIGINAL-TUPLE-RECOVERY.md) — no original 3,200-entry roster, serialization grammar, native transport or original Shadow Play recovered.
- [Quant8 benchmark source](https://github.com/JesseBrown1980/ASOLARIA-AS-NEURAL-NETWORK/blob/4cc7624fb51ff8a64051ace7a1ff62edaa51d422/tools/behcs/quant-huge-message-benchmark.mjs), [unit test](https://github.com/JesseBrown1980/ASOLARIA-AS-NEURAL-NETWORK/blob/4cc7624fb51ff8a64051ace7a1ff62edaa51d422/tests/quant-huge-message-benchmark.unit.test.mjs), and [benchmark receipt](https://github.com/JesseBrown1980/ASOLARIA-AS-NEURAL-NETWORK/blob/4cc7624fb51ff8a64051ace7a1ff62edaa51d422/docs/ACER-QUANT-HUGE-MESSAGE-BENCH-2026-06-11.hbp) — the concrete four-channel 3,200-byte tupleBuffer; Node/Float64 benchmark, not live-fabric binding, fidelity unswept.
- [Q-PRISM metadata-prior quant chunk](https://github.com/JesseBrown1980/With-Felipe-Miguel-Olimpio-da-Cruz-as-The-omega-and-Aether.../blob/b793c6a294d5d12776bc371932e9ee29021c3cae/beginning/11-laws-qprism-ladder-2026-07/vendor/Q-PRISM-human-organoid-neural-stream-as-a-high-dimensional-control/src/qprism-quant-chunk.mjs) and [its unit test](https://github.com/JesseBrown1980/With-Felipe-Miguel-Olimpio-da-Cruz-as-The-omega-and-Aether.../blob/b793c6a294d5d12776bc371932e9ee29021c3cae/beginning/11-laws-qprism-ladder-2026-07/vendor/Q-PRISM-human-organoid-neural-stream-as-a-high-dimensional-control/test/qprism-quant-chunk.test.mjs) — 3,200-byte metadata-prior tuple; explicitly not raw reconstruction or neural decode.
- [Q-PRISM Stage 2 specification](https://github.com/JesseBrown1980/Q-PRISM-human-organoid-neural-stream-as-a-high-dimensional-control/blob/b4a21a25381d6920b7aab92c94c3c3e1420fc9e4/docs/STAGE2-CUBE-ABSORPTION.md), [feature-window quant source](https://github.com/JesseBrown1980/Q-PRISM-human-organoid-neural-stream-as-a-high-dimensional-control/blob/b4a21a25381d6920b7aab92c94c3c3e1420fc9e4/qprism/cube_absorb.py), and [tests](https://github.com/JesseBrown1980/Q-PRISM-human-organoid-neural-stream-as-a-high-dimensional-control/blob/b4a21a25381d6920b7aab92c94c3c3e1420fc9e4/tests/test_cube_absorb.py) — 3,200-byte feature-window tuple plus separate 60D selector; Zeta stand-in and E=0 boundary.
- [Aether `quants/head8` README](https://github.com/JesseBrown1980/With-Felipe-Miguel-Olimpio-da-Cruz-as-The-omega-and-Aether.../blob/b793c6a294d5d12776bc371932e9ee29021c3cae/quants/head8/README.md), [provenance](https://github.com/JesseBrown1980/With-Felipe-Miguel-Olimpio-da-Cruz-as-The-omega-and-Aether.../blob/b793c6a294d5d12776bc371932e9ee29021c3cae/quants/head8/PROVENANCE.md), [Rust source](https://github.com/JesseBrown1980/With-Felipe-Miguel-Olimpio-da-Cruz-as-The-omega-and-Aether.../blob/b793c6a294d5d12776bc371932e9ee29021c3cae/quants/head8/src/lib.rs), and [tests](https://github.com/JesseBrown1980/With-Felipe-Miguel-Olimpio-da-Cruz-as-The-omega-and-Aether.../blob/b793c6a294d5d12776bc371932e9ee29021c3cae/quants/head8/tests/quant8.rs) — integer-only Rust 1.81 bit-exact port of the benchmark's eight computed channels and 3,200-byte tupleBuffer; benchmark fidelity to live engines remains unswept.
- [Quant8 code-grounded definitions](https://github.com/JesseBrown1980/ASOLARIA-AS-NEURAL-NETWORK/blob/4cc7624fb51ff8a64051ace7a1ff62edaa51d422/docs/QUANT8DEFS-CODE-GROUNDED-2026-06-11.hbp) and [Zeta/von-Mangoldt addendum](https://github.com/JesseBrown1980/ASOLARIA-AS-NEURAL-NETWORK/blob/4cc7624fb51ff8a64051ace7a1ff62edaa51d422/docs/QUANT8DEFS-ZETA-VONMANGOLDT-ADDENDUM-2026-06-11.hbp) — benchmark stand-ins versus the separately documented live-engine formulas.
- [Q-PRISM Host-8 source](https://github.com/JesseBrown1980/Q-PRISM-human-organoid-neural-stream-as-a-high-dimensional-control/blob/b4a21a25381d6920b7aab92c94c3c3e1420fc9e4/host8/qprism_cube_host8.rs), [P-NP native PRISM source](https://github.com/JesseBrown1980/P-NP/blob/main/native/src/prism.rs), and [native protocol](https://github.com/JesseBrown1980/P-NP/blob/main/native/PRISM_256_1024_PROTOCOL.md) — pinned exact 3,200-byte cube ↔ 2,560-symbol representation and SHA checks.
- [Universe Simulator Law 38](https://github.com/JesseBrown1980/ASOLARIA-UNIVERSE-SIMULATOR-with-gravity-light-time-space-color-rime-winding-drills/blob/3f9f42dab6247c40b30921b253e3f73c9e942ca5/books/LAW-38-GLYPH-TONGUES-COMMAND-TUPLES.md), [glyph_tuple_language.py](https://github.com/JesseBrown1980/ASOLARIA-UNIVERSE-SIMULATOR-with-gravity-light-time-space-color-rime-winding-drills/blob/3f9f42dab6247c40b30921b253e3f73c9e942ca5/glyph_tuple_language.py), and [CODEBOOK.md](https://github.com/JesseBrown1980/ASOLARIA-UNIVERSE-SIMULATOR-with-gravity-light-time-space-color-rime-winding-drills/blob/3f9f42dab6247c40b30921b253e3f73c9e942ca5/CODEBOOK.md) — 60D+ declarative command grammar, 1,024-symbol tongue and E=0 reference fixture; not a 3,200 roster.
- [Acer Glyph Codec v1 contract](https://github.com/JesseBrown1980/asolaria-omega-omnibit-tournament/blob/main/contracts/ACER-GLYPH-CODEC-V1.hbp) — Tuple60 type-only, catalog hint 3,200 with unresolved unit, distinct route-tail packet.
- [Omega operator catalog source](https://github.com/JesseBrown1980/asolaria-omega-omnibit-tournament/blob/main/reference/omega-operator-catalog-v0/omega_operator_catalog.rs) and [test receipt](https://github.com/JesseBrown1980/asolaria-omega-omnibit-tournament/blob/main/provenance/receipts/operator-catalog/OPERATOR-CATALOG.hbp) — 40 stable operator IDs and recorded inverse tests.
- [Combined quant registry](https://github.com/JesseBrown1980/Algorithms-of-Asolaria/blob/d399d13093c7947605682da3ef769bfd8cbe9535/ASOLARIA-COMBINED-QUANT-REGISTRY-2026-07-13.hbp) and [62-entry quant lattice](https://github.com/JesseBrown1980/Algorithms-of-Asolaria/blob/d399d13093c7947605682da3ef769bfd8cbe9535/ASOLARIA-COMBINED-QUANT-LATTICE-2026-07-13.hbp) — 28 normalized public slots, 62 heterogeneous entries, explicit 8 / ~28 / 40+ count-unit separation.
- [Quant measured addendum](https://github.com/JesseBrown1980/Algorithms-of-Asolaria/blob/d399d13093c7947605682da3ef769bfd8cbe9535/ASOLARIA-COMBINED-QUANT-MEASURED-ADDENDUM-2026-07-13.hbp) — Q4 3,200 bytes, Q8v2 3,260 bytes, restore capability 0.
- [LightDOOR source](https://github.com/JesseBrown1980/lightDOORwsMs/blob/main/README.md) — 1,024-bucket count-sketch plus 3,200-byte tail; 40/40 reported byte-identical engine comparisons; explicit address-not-archive boundary.
- [OMNIEVENT47 bridge audit](https://github.com/JesseBrown1980/Algorithms-of-Asolaria/blob/d399d13093c7947605682da3ef769bfd8cbe9535/OMNIEVENT47-CATALOG-STAMPING-AND-FABRIC-LEDGER-2026-07-13.md) — D1–D47 grounded; D48–D60 unresolved; selector opaque/null until owner registry exists.
- [CIPC203 original weighted network](https://github.com/JesseBrown1980/P-NP/blob/main/docs/collective-atlas/CIPC203-ORIGINAL-COLOR-NETWORK.md) and [CIPC169 original-network DAG](https://github.com/JesseBrown1980/P-NP/blob/main/docs/collective-atlas/CIPC169-ORIGINAL-NETWORK-FUNCTION-DAG.md) — authenticated stimulus archive hash, four CNF members, exact registrations, weights and replay/native acceptance boundary.
- [CIPC40 function discovery results](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC40-FUNCTION-DISCOVERY-RESULTS.md) and [CIPC41 overlapping tuple results](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC41-OVERLAPPING-TUPLES-RESULTS.md) — separate capped pilots.
- Collective Book of Laws turns 0686–0688 — source-recorded distinction between translucent transfer/residual and null space; source concordance, not yet a native P-NP schema.

## Change control

This is an additive working specification. It does not rewrite historical certificates, upgrade diagnostics to acceptance, claim a universal 3,200 bound, or claim that the complete source archive has been semantically audited.


## 5. Brown sphere finite-matrix capacity criterion — CIPC-204

[CIPC-204 specification](CIPC-204-BROWN-SPHERE-FINITE-MATRIX-CAPACITY.md) formalizes the proposal as two separate obligations: (a) tuple/witness capacity and (b) efficient retrieval. For a declared finite input universe, one-state-per-record storage requires T_N <= M_N; compressed encodings require a task-sound decoder or witness extraction rule. For SAT with n variables, the full assignment universe has 2^n members, but a solver need not store all assignments—it must find a valid witness or certify UNSAT without exponential enumeration. The exact CIPC203 archive is now source-backed and has a full 1,179-component native local-function replay; it is the first proposed stimulus for the separate C204 Brown-sphere capacity/retrieval experiment, not a completed C204 capacity or end-to-end Brown-sphere witness-retrieval result. The historical RIME 3,200-tuple statement is not a proven maximum, and the 2^60 Brown-Hilbert prefix count is an address-space count, not demonstrated resident witness capacity. Finite-domain correctness and standard asymptotic P=NP are separate acceptance levels. Current C204 status: specification only; all capacity, encoding, retrieval and scaling gates OPEN.


## 6. Prior finite-SAT experiments and Brown sphere mapping — CIPC-204

CIPC56–59 are the established finite-SAT baseline and must be reused rather than repeated: CIPC56 checked 144 synthetic CNFs (82 SAT/62 UNSAT) with agreement among exact variable elimination, independent bitsets, Z3 and a separate C audit of 3,354,624 assignments; CIPC57 checked 64 modular assemblies up to 57 variables plus 24 unstructured controls; CIPC58 checked 32 further cases with automatic separator discovery (114 blocks, 113 hits, one miss) and found recognition overhead can exceed rebuilding cost on small cases; CIPC59 checked four 4,096-record address streams with 9,216 local assignments, 131,072 separator-count comparisons and 95,608 witness checks, obtaining 12.62% aggregate paid-byte savings excluding shared bank/interpreter. These are finite experimental results, not a uniform complexity theorem. Historical source records: [CIPC56 results](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC56-FINITE-SAT-RESULTS.md), [CIPC57 results](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC57-SAT-SEPARATOR-RESULTS.md), [CIPC58 results](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC58-AUTOMATIC-SEPARATOR-RESULTS.md), [CIPC59 results](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC59-STATEFUL-ADDRESS-RESULTS.md). CIPC96's matrix-free HTTP/0 service is a separate 27-cell stencil computation; it demonstrates addressed on-demand arithmetic, not SAT witness capacity. CIPC204's new obligation is to pin and reuse the existing Brown sphere implementation, bind the existing SAT tuple/bank records to it, and measure occupied capacity, collision/overflow behavior and charged retrieval costs.


## 7. Brown sphere structure recovered — matrix schema still OPEN

Prior project notes describe a common Brown center with 6/12/24/48 inward tetrahedral chambers in a cube, Pascal-modulo-three addressing folded into 27 balanced-ternary coordinates, and 48 signed views in four families. The Brown center is fixed under signed-coordinate transformations. A representation that groups threefold rotational equivalents must retain orientation/channel data to reconstruct labeled forms. These structural facts do not yet define the full ordered coordinate schema, address function, decoder, overflow rule or numeric matrix capacity. Keep the Brown sphere distinct from the native Brown free-center triple `(S,d_A,d_B)` and from the Brown-Hilbert `2^60` fixed-depth prefix address space. CIPC204 is the first place where these structures are being connected to an explicit SAT witness-capacity test; that mapping remains OPEN.


## 8. CIPC-204 correction — reuse the built Brown sphere

The Brown sphere is not awaiting design. The Asolaria / Matrix Law work already contains the nested 6/12/24/48 inward tetrahedral-chamber construction, 27-coordinate balanced-ternary / Pascal-modulo-three fold, length-48 Pascal construction, 48 signed views in four families, common center, and existing tuple/address/recompute architecture. The project record includes 2,304 geometric membership checks and native Pascal / 48-chamber implementation work. See [STZ9 RIME 27 law source](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/laws/RIME-27-LAWS-operator-original-2026-07-23/STZ9.md), [The Radiated Slice](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/THE-RADIATED-SLICE.md), and [Addressably Addressing](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/ADDRESSABLY-ADDRESSING.md). CIPC204 must reuse those implementations unchanged and integrate the existing CIPC56–59 SAT banks into them. The open work is end-to-end SAT record mapping, occupied-state/capacity measurement, collision/round-trip/overflow controls, and fully charged freeze/play/retrieval costs—not redesign of the Brown sphere.


## 2026-12-11 view-group identity guard

The native CIPC204 group audit shows that the CIPC169/CIPC170 six-variable local transformation family and CIPC145's three-coordinate B3 signed-permutation family are different groups, despite both containing 48 views. The local group has four elements of order 12; B3 has none. Their element-order histograms differ, so a simple relabeling of view IDs cannot be a composition-preserving identification. See [CIPC204 view-group comparison](CIPC204-VIEW-GROUP-NONIDENTITY-20261211.md) and `native/src/cipc204_view_group.rs`. A SAT-to-Brown transport must be an explicit payload-level map with its own round-trip and witness tests.
