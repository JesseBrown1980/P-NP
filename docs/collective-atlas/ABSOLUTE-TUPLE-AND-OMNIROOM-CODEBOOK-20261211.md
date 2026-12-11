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

Source recovery has now identified the original meaning of the 3,200-engine statement and several distinct room/tuple structures. The exact terms “omniroom” and “absolute tuple string”, and the proposed one-room maximum, still lack a complete canonical schema.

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

This is a concrete, source-identified stimulus used by the P-NP color/DAG work. It is **not automatically the stimulus for the original 3,200-engine tuple hypothesis**; that mapping remains open.

- Original network archive SHA-256: `4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5`.
- Four embedded CNF hashes were checked against the archive manifest.
- CIPC169 independently rederived component ownership and exact registrations. Each of the 1,179 local components has eight registered variables: two boundary/exterior variables followed by six interior/summed variables.
- The registration order is part of function identity. CIPC169 defines identity as the complete Boolean relation under that registration, not the unweighted count alone.
- Integer weights remain separate exact coefficients. A color/phase representation does not encode arbitrary integer amplitude or weight information.
- CIPC203 reports 301,824 relative truth cells matching the original bitmask evaluator, 4,716 ordinary boundary values matching, and 4,716 weighted boundary values matching. Its partial-state checks preserve UNKNOWN as UNKNOWN; UNKNOWN is not a witness of a satisfying completion.
- Status boundary: CIPC203 used a separate NumPy integer replay and did not execute an archived binary. The native Rust 1.81/Clippy/independent-evidence gate covers four authenticated component fixtures, not a native replay of all 1,179 components. Do not silently upgrade the latter to native acceptance.

| Stimulus member | Variables | Clauses | Boundary width | Components | CNF SHA-256 |
|---|---:|---:|---:|---:|---|
| w28 bank r0 | 1,216 | 4,356 | 28 | 198 | `82a0e1ae8a00ef5c4c4edeb83291fe7386d2fd9877adcc83cb8da69003527f89` |
| w28 unseen r1 | 1,252 | 4,789 | 28 | 204 | `71e9763fc234d221e771f0127e40c8f800775ef8af93416006a9d855e2e60d1e` |
| w28 unseen r2 | 1,258 | 4,776 | 28 | 205 | `0552a26b43b19577cbe1e2bdedaf66c06ef7d206199c10957770754caf67f0de` |
| w48 unseen r2 | 3,480 | 13,543 | 48 | 572 | `7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9` |

A new experiment using this stimulus must declare whether it reuses the exact archive hash, CNF member, component registration, boundary assignment, weight vector, reference/phase and replay implementation. Any difference creates a new stimulus/experiment ID. Re-running the same exact truth-table checks without a changed hypothesis or independent verifier is not a new discovery.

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
| RIME Law 2, July 23, 2026 | “3,200 tuples” are omnidirectionally played as **engines**, not as glyphs; they operate on collections of data and density helps power the next level. | No complete 3,200-engine roster, canonical IDs, wire grammar, or proof that 3,200 is a maximum. |
| Q-PRISM quant atlas, July 13, 2026 | A historical four-channel `tupleBuffer` is exactly **3,200 bytes**: Turbo 1,024 + sign bits 128 + Zeta 1,024 + histogram 1,024. | It is not the 3,200-engine roster, not a maximum tuple length, and not a self-contained eight-channel packet. Triple, Quadruple, prime-power accumulation and scale are computed but omitted from that buffer. |
| Acer Glyph Codec v1 contract | `tuple_dim=60` is a 60-axis type whose semantic binding is explicitly held; `CATALOGHINT value=3200` has **unit unresolved** and is explicitly not equal to packet bytes; `quant8_route_tail_bytes=3200` is a separate original fixed packet with `complete_reconstruction_payload=0`. | It does not identify 3,200 as functions, bytes, glyphs or a maximum; it does not define the absolute tuple string or provide a complete reconstruction payload. |
| CIPC40 pilot | A new bounded discovery registry was capped at 3,200 entries; six generators over three active qutrits produced 4,822 candidate transitions and a 3,200-entry partial sixth layer. | It is explicitly a new pilot, not the original historical roster. |
| CIPC41 pilot | A new four-coordinate overlapping-tuple registry used a 3,200-entry cap; the reported registry had 2,455 length-four entries. | It is not the original 3,200-engine inventory or proof of a global maximum. |
| HyperBEHCS 60D | One addressable glyph-word is represented as a 60-coordinate tuple; at BEHCS-1024 the address capacity is `1024^60 ≈ 10^180`. | Address capacity is not materialized storage, a 3,200-byte payload, or a 3,200-function roster. D48–D60 semantics remain unresolved in the OmniEvent source ledger. |
| Host8 handle | An 8-byte truncated SHA-256 handle derived from a 60-glyph tuple. | It is not a unique identity: different full addresses can collide. The source says it was retired as an identity. |
| Host8 room | A positional eight-byte storage slot; the October source reports 12.5 billion rooms, addressed by position (n) and an eight-byte encoding of its 27-trit word. | It is not the Host8 handle and not proven to be the same object as an OmniHotel/Omega room. A room-count change changes the address build. |
| OmniHotel prototype | A 12-lane × 100-shard (1,200-room) substrate is described; the audited minimal port overwrote 1,025 of 2,000 guest assignments. | The prototype is not a verified collision-free universal hotel. Its own documented overwrite failure must remain visible. |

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

This 27-glyph RIME dimension is not the same object as the separate 60-D HyperBEHCS address tuple. The 60-D tuple gives an address coordinate for glyph content; the 27 glyphs form one RIME dimension. Neither fact identifies an Omniroom with a Host8 room or proves a 3,200-function maximum.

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

These are related in the larger architecture, but they are not interchangeable. In particular, the Q-PRISM harness phrase “8-byte host” is a host/runtime description; it does not define an eight-byte room schema.

The Host8 positional room record is unusually specific: address (n), sector/offset placement, and an eight-byte 64-bit encoding of the 27-trit position. The separate eight-byte Host8 handle is a truncated hash and can collide. The room record reports a 300-million-position cloud decode check; the source also warns that changing the total room count changes the address build. These are storage/address facts, not a proof about tuple capacity.

### 4.3 What the 3,200 number means now

There are at least five distinct 3,200-related records:

1. **3,200 historical engines/tuples** in the July RIME source: inventory and serialization still missing.
2. **3,200 bytes** in the Q4 four-channel packet: exact channel arithmetic is documented.
3. **3,200-entry cap** in the CIPC40 bounded function-discovery pilot: partial generated registry, not original roster.
4. **3,200-entry cap** in CIPC41 overlapping-tuple discovery: partial four-coordinate registry, not original roster.
5. **A 3,200 catalog hint** in Acer Glyph Codec v1: the contract explicitly leaves its unit unresolved and states it is not equal to the 3,200-byte packet.

No source supports treating any of these as a universal maximum number of functions in one tuple, or a maximum payload in one Omniroom.

### 4.4 The implemented 60-axis type and the 40-operator catalog

The Acer Glyph Codec v1 source defines `Tuple60` as exactly 60 signed 64-bit integer axes. Its contract explicitly marks the tuple's semantic binding as **TYPE_ONLY** and **HELD**: the axis count and integer representation exist, but learned noun/verb meanings, executable glyph opcodes and tuple-command bindings are not complete. The 60-axis type must not be relabelled as a 3,200-entry function tuple.

The separate Omega operator catalog contains **40 stable operator IDs, 0–39**:
- IDs 0–7: eight inherited RNQ operators, exact at the 8-bit scope;
- IDs 8–19: twelve newly specified TRI12 chunk-direction transforms;
- IDs 20–39: twenty newly specified PI20/icosahedron-face transforms.

The operator receipt records 18 tests passing, including inverse checks, floor-symbol round trips at 6/8/10/12 bits, and boundary lengths through 16,381. This is a verified 40-operator computational catalog, not a recovered 3,200-engine roster. Its newer transforms are software coordinate permutations, not physical sectors or lenses.

The Acer codec contract also records 168 typed direction cells from 42 prime-lag selectors × two projections × two traversals, and a separate 6,912-cell nested Cartesian proposal that is **held and not materialized**. Neither count supplies the missing unit for the 3,200 catalog hint.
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
| 3,200 engine roster | RIME Law 2; CIPC36 | Source meaning recovered; complete roster and wire grammar OPEN |
| Acer catalog hint 3200 | Acer Glyph Codec v1 contract | Unit explicitly unresolved; separate from packet bytes |
| Tuple60 / 40 operator catalog | Acer Glyph Codec v1; Omega operator catalog | Tuple60 is type-only; 40 stable operator IDs have their own test receipt; neither is the 3,200 roster |\n| Q4-3200 packet | Algorithms-of-Asolaria quant atlas | Four-channel 3,200-byte historical buffer; not an eight-channel packet |\n| CIPC40/CIPC41 registries | P-NP archived records | New bounded 3,200-entry pilots; not the original roster |\n| Omega/Host8 room taxonomy | RIME Law 2; Addressably Addressing | Several distinct room/handle types; Omniroom mapping OPEN |\n| Null-space / translucent residual | RIME Laws 0–2; collective Book of Laws turns 0686–0688 | Distinct typed roles; executable state transition OPEN |\n| Absolute tuple/Omniroom bound | Not yet recovered | No universal maximum accepted |

## 8. Open obligations

- Complete the formal typed transition for the source model's null-space seed becoming a new 1; retain the source wording but do not infer an implementation from it.
- Recover the canonical definition of “omniroom” and “absolute tuple string”, plus the complete original 3,200-engine roster and wire grammar. RIME Law 2 identifies the engine-level meaning but does not supply the roster. CIPC36 records that gap explicitly.
- Audit the entire function registry and source archive for duplicate identities, inverse pairs, compatible projections, and common generators before claiming a complete codebook.
- Add machine-readable codebook entries and graph nodes only after source IDs and schema are stable.
- Compare support-aware color-expression DAG reuse against the registered Boolean DAG with full cost accounting; do not repeat the small ABC example.
- Keep general asymptotic P vs NP **OPEN**. This codebook does not change that status.

## Change control

This is an additive working specification. It does not rewrite historical certificates, upgrade diagnostics to acceptance, claim a universal 3,200 bound, or claim that the complete source archive has been semantically audited.
