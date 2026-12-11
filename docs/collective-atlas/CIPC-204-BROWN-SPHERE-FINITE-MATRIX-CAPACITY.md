# CIPC-204 — Brown Sphere Finite-Matrix Capacity Criterion

**Date:** 2026-12-11  
**Status:** FORMAL SPECIFICATION / EXPERIMENT PROTOCOL — theorem not yet proved; SAT experiment not yet run  
**Purpose:** turn the Brown sphere finite-universe proposal into a falsifiable capacity-and-retrieval claim, using the authenticated CIPC203 SAT network as the first stimulus.

## 1. Claim under examination

The proposal is that a finite matrix (the proposed Brown sphere substrate) can contain the tuple states needed to represent the relevant witnesses for a declared finite problem universe.

This document does not assume that the historical 3,200-tuple statement is the matrix maximum, that a 3,200-byte Quant8 packet is a witness store, or that a large address space is usable computational capacity. Those are separate claims and require separate evidence.

The first result sought is a **finite-domain representation theorem** for a precisely declared input bound. A standard asymptotic P=NP theorem would require a single uniform algorithm whose time is polynomial in the input length for every input size; a fixed finite lookup universe does not establish that result.

## 2. Definitions

Fix a problem family and an input-size bound N.

- I_N: the declared set of legal input instances with size at most N.
- W(x): the set of valid witnesses for input x.
- U_N = {(x,w): x in I_N and w in W(x)}: the complete set of input/witness pairs in the declared universe.
- T_N = |U_N|: the required tuple population if every valid input/witness pair is represented separately.
- M_N: the number of distinct addressable matrix states actually available to the implementation under the declared memory and address rules.
- E_N: the encoding from input/witness pairs (or their registered tuple records) to matrix states.
- D_N: the decoder that reconstructs a represented pair or its required semantic data.
- R_N: the retrieval procedure that, given x, returns a valid w or correctly reports that no witness exists.

All counts must state their units. A tuple count, tuple length, byte count, bit count, address count, and number of executable operators are not interchangeable.

## 3. Capacity proposition

### Proposition C204-A — injective one-state-per-record capacity

If every member of U_N must occupy its own distinct matrix state, then a necessary condition is

`T_N <= M_N`.

If the matrix has M_N addressable states, any injective encoding of T_N distinct records requires at least `ceil(log2(T_N))` address bits. If the physical implementation has a fixed number B_N of storage bits and arbitrary bit patterns are usable, then its raw state ceiling is at most `2^B_N`; metadata, reserved states, error correction, and addressing overhead reduce usable capacity.

This is a counting statement only. It says nothing about whether a valid witness can be found efficiently.

### Proposition C204-B — sound compression

A non-injective encoding is allowed only if every collision is semantically safe for the task. For fixed input x, if E_N(x,w1) = E_N(x,w2), the decoder/retriever must preserve every property needed to decide validity and produce a valid witness. If the compression merges a satisfying and a nonsatisfying state without a sound reconstruction rule, it is not a valid witness encoding.

Thus the correct condition for compressed storage is not merely a small tuple count. It is a proved, task-sound encoding with a decoder or a sound witness extraction procedure.

## 4. Retrieval proposition — the missing computational obligation

### Proposition C204-C — finite-domain solver consequence

For the declared finite input set I_N, suppose:

1. Every relevant witness is represented, or there is a proved sound compressed representation.
2. E_N is total on the declared domain and preserves all information required by the verifier.
3. R_N returns a valid witness for satisfiable inputs and correctly rejects unsatisfiable inputs.
4. Encoding, matrix access, retrieval, decoding and verification costs are all measured and charged.
5. The procedure never hides an exhaustive search, uncharged precomputation, or an external lookup table outside the declared matrix.

Then the construction is a correct solver for that declared finite domain. Its runtime and storage bounds must be reported as functions of N and the actual instance encoding.

This finite-domain consequence does **not** by itself prove P=NP. To obtain a standard P=NP result, the same uniform construction must work for unbounded input sizes and satisfy a polynomial runtime bound in the input length, with all preprocessing and advice accounted for under the standard model.

## 5. SAT cardinality warning

For a Boolean formula with n variables, there are `2^n` complete assignments. If the design stores every assignment separately, it needs at least `2^n` distinct states (or n bits per assignment record plus indexing/metadata). But a SAT solver does not need to store every assignment: it needs to find one satisfying assignment, or prove none exists.

Therefore, the relevant P-versus-NP test is not just whether the matrix can hold all assignments. It is whether the matrix architecture can find a satisfying assignment, or certify that none exists, in polynomial time without enumerating an exponential number of candidates.

For an NP verifier with certificates of at most p(n) bits, the raw certificate universe can contain up to `2^{p(n)}` strings. A finite matrix can hold this for a fixed n if sufficiently large, but that count alone supplies no efficient selector.

## 6. First exact stimulus: CIPC203 original weighted SAT network

Use the already source-identified CIPC203 stimulus; do not substitute a different 3,200-byte tuple or an unrelated pilot.

- Original network archive SHA-256: `4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5`.
- Four embedded CNF members; each member's hash is listed in the absolute tuple codebook.
- 1,179 local components.
- Each local component has eight registered variables: two boundary/exterior variables followed by six interior/summed variables.
- Existing CIPC203 replay reports 301,824 relative truth cells, 4,716 ordinary boundary values, and 4,716 weighted boundary values matching the original bitmask evaluator.
- Existing replay used a separate NumPy integer implementation. The native Rust gate covers four authenticated component fixtures, not a native replay of all 1,179 components.

These are baseline facts from the existing source ledger. This protocol does not upgrade them to a full native acceptance.

### 6.1 Required per-instance records

For each of the four CNF members, freeze and record:

1. CNF SHA-256, variable count, clause count, literal order and exact parser version.
2. The exact witness definition (assignment bit-vector) and independent SAT verifier.
3. The complete registered component roster and ordered variable registration.
4. Boundary assignments, interior variables, weights and phase/reference fields.
5. Tuple schema, tuple count, tuple length, serialized byte length and address width as separate fields.
6. Matrix state count M_N, reserved/unusable states, collision policy and overflow behavior.
7. Encoding/decoding source hashes and independent round-trip results.
8. Retrieval algorithm, deterministic operation count, memory traffic, and all preprocessing costs.
9. A baseline solver result and independently checked witness or UNSAT certificate.

No count may be inferred from a byte length or from the number of address prefixes.

### 6.2 Positive and negative controls

- Positive SAT controls: known satisfying assignments are encoded, decoded, and independently verified.
- Negative witness controls: mutate one or more assignment bits and confirm invalid assignments are rejected.
- UNSAT controls: use a known UNSAT instance with an independently checkable proof format (for example, DRAT/LRAT where supported); a timeout is not an UNSAT proof.
- Collision controls: deliberately create two distinct witness records and test whether the encoding collides. Any collision must either be impossible under the encoding proof or be shown harmless by a sound decoder.
- Capacity controls: fill the declared matrix to its exact usable limit, test the next insertion, and verify the declared overflow behavior.
- Tamper controls: alter tuple metadata, registration order, weights, source digest and address; the independent verifier must reject every semantically invalid mutation.

### 6.3 Scaling series

Run a declared sequence of increasing input sizes. For every size report:

| Measure | Required record |
|---|---|
| Input size | Variables, clauses, literal count and input bytes |
| Witness universe | Exact count if enumerable, otherwise a proved upper bound |
| Tuple population | Number of records and count unit |
| Matrix capacity | Usable states, bits, bytes and address width |
| Encoding | Time, operations, bytes written and collision count |
| Retrieval | Time, operations, states visited, branches and bytes read |
| Verification | Time and independent acceptance |
| Preprocessing | Full cost, amortization rule and whether input-dependent |
| Baseline | Same-instance SAT solver time and proof artifact |
| Reproducibility | Source hashes, toolchain, command and receipt |

A polynomial claim requires a justified asymptotic upper bound, not a fit to a few measurements. Report raw counts as well as elapsed time.

## 7. Brown sphere interface obligations

Before the Brown sphere can be assigned a numeric capacity, its concrete matrix model must specify:

- the exact state alphabet and number of independent coordinates;
- whether coordinates are bits, trits, integer lanes, or typed records;
- the address function and whether it is injective over the declared domain;
- whether the matrix is physically allocated, virtual, generated on demand, or a combination;
- the decoder and all retained side information;
- whether the center/free-space coordinate is stored or fixed by a proved restriction;
- the overflow rule and extension rule when N grows;
- the exact costs of generating a state, locating it and retrieving a witness.

The Brown free-center triple in the codebook is injective only with its retained center S and differences d_A,d_B; the S=0 slice is a restriction and must not be silently imposed on arbitrary tuples. Similarly, the existing 2^60 Brown-Hilbert fixed-depth prefix count is an address-space count, not a proof that 2^60 arbitrary witness records are physically resident or efficiently searchable.

## 8. Link to the ABC prime-power work

The ABC surplus identity and its local p-adic certificates are exact arithmetic components. They may supply exact tuple fields or arithmetic predicates in a future encoding. They do not establish the SAT witness-retrieval algorithm, matrix capacity, or a P=NP result. Keep the ABC uniform bound OPEN and keep the complexity claim independently testable.

## 9. Acceptance gates

- **C204-SOURCE:** exact stimulus and all source hashes pinned.
- **C204-SCHEMA:** tuple, matrix, address, decoder and overflow schemas complete.
- **C204-CAPACITY:** exact usable M_N and a checked capacity/overflow boundary.
- **C204-ENCODING:** injective or proved task-sound encoding; independent round-trip and collision controls pass.
- **C204-RETRIEVAL:** SAT witness retrieval and UNSAT decision are independently checked; all costs charged.
- **C204-SCALING:** increasing-size series with a proved polynomial bound, not just empirical timing.
- **FINITE-DOMAIN:** may be accepted only for the exact declared finite domain after all applicable gates pass.
- **STANDARD-P=NP:** remains OPEN until a uniform polynomial-time construction for unbounded input sizes is proved.

Current status: **SPECIFICATION WRITTEN; NO C204 EXPERIMENT OR CAPACITY THEOREM ACCEPTED.**

## 10. Source links

- [Absolute tuple and omniroom codebook](ABSOLUTE-TUPLE-AND-OMNIROOM-CODEBOOK-20261211.md)
- [Tuple/room source registry](TUPLE-ROOM-SOURCE-REGISTRY-20261211.hbp)
- [CIPC203 original weighted network](CIPC203-ORIGINAL-COLOR-NETWORK.md)
- [CIPC169 original-network function DAG](CIPC169-ORIGINAL-NETWORK-FUNCTION-DAG.md)
- [CIPC-ABC-01 prime-power surplus specification](CIPC-ABC-01-PRIME-POWER-SURPLUS.md)
