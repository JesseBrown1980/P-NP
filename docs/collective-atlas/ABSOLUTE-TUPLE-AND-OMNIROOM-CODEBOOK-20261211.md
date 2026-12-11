# Absolute tuple and omniroom codebook — working specification

Date: 2026-12-11  
Status: **STRUCTURAL CODEBOOK DRAFT — numeric ceiling and universal claims unproved**

## Purpose

Give a new agent one entry point for identifying the represented object, its domain, the information retained by each encoding, the operations that may be applied, the exact reconstruction path, and the evidence required before a result can be reused. This document is a navigation and verification contract, not a claim that all historical material has already been semantically audited.

## 1. Vocabulary and object identity

The following terms are used as provisional interface names. They must be tied to an original source definition before being treated as mathematical primitives.

- **Stimulus object:** the exact source object being transformed or queried. Record its source hash, ordered coordinates, domain, weights, phase/reference data, and the process/slice at which it is observed.
- **Tuple:** an ordered finite collection of function outputs or registered function identifiers associated with one stimulus object. A tuple is not identified by its length alone: order, types, domains, coordinate registration, and decoder all matter.
- **Omniroom:** a proposed finite container/addressing unit for a tuple and its associated process/slice metadata. The term is not yet given a canonical mathematical definition in the reviewed source.
- **Slice:** a declared restriction of the stimulus or process state. Record the restriction map and whether it is injective, surjective, or lossy.
- **Shadow:** a derived observation/projection. A shadow is reusable only with its reconstruction map or a proof that the target operation depends solely on that shadow.
- **Codebook:** the complete mapping from source objects and registered operations to tuple encodings, addresses, reconstruction rules, and evidence records.

Until the original definitions are recovered, “omniroom”, “absolute tuple string”, and “one-omniroom maximum” remain named hypotheses, not accepted definitions.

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

## 3. Established reconstruction mechanisms and their boundaries

### 3.1 Brown free-center triple

For an ordered integer triple ((A,B,C)), the native source `native/src/relic.rs` defines:

`S=A+B+C`, `d_A=3A-S`, `d_B=3B-S`, and `d_C=-d_A-d_B`.

The reconstruction is (A=(S+d_A)/3), (B=(S+d_B)/3), (C=(S+d_C)/3), with divisibility and round-trip checks. The retained triple ((S,d_A,d_B)) is injective on the tested integer domain. On the restricted slice (S=0), (C=-(A+B)), so any two components determine the third. Outside that slice, the center (S) must remain available.

**Do not** silently impose (S=0) on arbitrary tuples. The zero-sum slice is a restriction, not a universal property.

### 3.2 Registered cube shadows

CIPC155–156's four registered line-sum channels reconstruct the 3×3×3 cube under their stated registration. Three ordinary axial projections alone do not: a nonzero ghost cube shares those projections with zero. The reconstruction contract therefore includes channel identity and registration, not just the projected values.

**Do not** apply a nonlinear operation to a lossy shadow unless it is proved to be well-defined on every fiber of the projection.

### 3.3 Diagonal color-equivariant rule

CIPC202 studies (F:mathbb F_3^3	omathbb F_3) satisfying
(F(a+t,b+t,c+t)=F(a,b,c)+t). Exactly these rules have
(F(a,b,c)=a+H(b-a,c-a)), where (H) is a nine-cell table. The family contains (3^9=19,683) rules and is closed under composition.

This identity concerns a restricted three-input rule family. It is not the Brown zero-sum condition, does not imply that arbitrary eight-input SAT factors are equivariant, and does not preserve arbitrary signed magnitudes or weights by itself.

CIPC203 tested relative-color execution on 1,179 original local components. The explicit color-table route was about 53.7× slower than the packed bitmask route in the recorded local workload. Keep the Boolean/bitmask path as the performance control.

### 3.4 Registered Boolean function DAG

`native/src/collective_boolean_dag.rs` interns repeated Boolean subfunctions while retaining local coordinate registration. The registration and bank are part of a function handle's meaning. Reuse is valid only when ordered support and registration agree, or when an explicitly verified transport relates them.

**Do not** equate a repeated numerical count with a repeated Boolean function. Do not discard variable order, phase, weights, support, or residual information.

## 4. Tuple length, payload size, and information limits

No universal maximum tuple length is established by the current reviewed records. In particular, the proposed value **3,200** is not accepted as a theorem or implementation limit.

A defensible maximum requires all of the following:
1. A formal definition of one tuple, including whether its length counts functions, symbols, bytes, bits, fields, or address slots.
2. A formal definition of one omniroom and the allowed occupancy/overflow behavior.
3. A fixed process and slice, with the exact set of admissible states (Omega).
4. A specified decoder and a proof of whether it must distinguish all states in (Omega).
5. A proof that the claimed maximum is attained and that no longer valid tuple is admissible under those same rules.
6. A machine-level representation test if the claim is also about bytes or memory.

For a lossless fixed-length binary code that distinguishes every state in a finite set (Omega), the basic lower bound is
(L\ge\lceil\log_2|\Omega|\rceil) bits. This is a lower bound on information capacity, not a derivation of an omniroom maximum. Variable-length codes, side information, process state, shared dictionaries, and external references must be counted explicitly.

**Null and zero are not interchangeable by default.** If the decoder must distinguish “no value” from the numeric value zero, the encoding needs a distinct tag/state or an equivalent unambiguous framing rule. Calling null “free” does not remove the information needed to distinguish it.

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
| Absolute tuple/omniroom bound | Not yet recovered | Hypothesis; no numeric maximum accepted |

## 8. Open obligations

- Recover the user's exact intended definition of the final “null 0 space that wants the 1…” phrase; it may change the state alphabet and tuple schema.
- Recover original source definitions for “omniroom”, “absolute tuple string”, and the proposed 3,200 quantity from the private Master Collective Book/source concordance. The public repo currently links those controlled sources but does not contain their private contents.
- Audit the entire function registry and source archive for duplicate identities, inverse pairs, compatible projections, and common generators before claiming a complete codebook.
- Add machine-readable codebook entries and graph nodes only after source IDs and schema are stable.
- Compare support-aware color-expression DAG reuse against the registered Boolean DAG with full cost accounting; do not repeat the small ABC example.
- Keep general asymptotic P vs NP **OPEN**. This codebook does not change that status.

## Change control

This is an additive working specification. It does not rewrite historical certificates, upgrade diagnostics to acceptance, claim a universal 3,200 bound, or claim that the complete source archive has been semantically audited.
