# CIPC-204 — Brown Sphere Finite-Matrix Capacity Criterion

**Date:** 2026-12-11  
**Status:** FORMAL SPECIFICATION / EXPERIMENT PROTOCOL — theorem not yet proved; SAT experiment not yet run  
**Purpose:** turn the Brown sphere finite-universe proposal into a falsifiable capacity-and-retrieval claim, using the existing CIPC56–59 finite-SAT evidence as the baseline and CIPC203 as the next larger weighted-network stimulus.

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

## 6. Existing finite-SAT results to reuse before any new run

CIPC204 must not repeat the earlier finite SAT experiments. The following historical records were reopened at the pinned source commit `ca56e94f413321e9115cf6c33650b60c37492455` and are the starting evidence:

### CIPC56 — finite SAT relation inheritance

- 144 synthetic CNFs at 8, 12 and 16 Boolean variables: 82 SAT and 62 UNSAT.
- Exact min-fill variable-elimination counts and reverse witnesses agreed with independent whole-space bitset enumeration and the installed Z3 decision procedure on all 144.
- A separate C audit checked 3,354,624 assignments; all counts and witnesses agreed.
- The frozen bank and completion tables were independently audited. No DRAT/UNSAT proof or arbitrary-size theorem was produced.
- The experiment was a fixed finite synthetic distribution; no conventional asymptotic P=NP claim.

Source records: [CIPC56 protocol](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC56-FINITE-SAT-PROTOCOL.md) · [CIPC56 results](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC56-FINITE-SAT-RESULTS.md).

### CIPC57 — exact hereditary SAT separators

- 64 chain assemblies from 2, 3, 6 and 8 local modules, up to 57 variables; 51 SAT and 13 UNSAT.
- All exact counts agreed across direct variable elimination, cold separator compilation and adaptive inheritance; all positive witnesses were checked.
- Z3 agreed on all 64 decisions; full-space bitset counts agreed on all 32 instances within 22 variables.
- 24 additional unstructured 16-variable controls agreed across direct elimination, bitsets and Z3.
- The decomposition and signed embeddings were supplied to the experiment; this was not an automatic arbitrary-CNF discovery theorem.

Source records: [CIPC57 protocol](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC57-SAT-SEPARATOR-PROTOCOL.md) · [CIPC57 results](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC57-SAT-SEPARATOR-RESULTS.md).

### CIPC58 — automatic SAT separators

- 32 chain, star, ring and random cases; 20 SAT and 12 UNSAT.
- Exact counts agreed across the three routes; Z3 agreed 32/32 and bitset counts agreed on all 20 small cases.
- Automatic primal biconnected decomposition and signed-isomorphism checking discovered 114 blocks: 113 hits and one miss/acquisition. Ring and random controls fell back.
- Matching/recognition overhead exceeded rebuilding on the small workload; cold compilation was preferable there.

Source records: [CIPC58 protocol](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC58-AUTOMATIC-SEPARATOR-PROTOCOL.md) · [CIPC58 results](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC58-AUTOMATIC-SEPARATOR-RESULTS.md).

### CIPC59 — stateful triadic SAT addressing

- Four deterministic 4,096-record streams; 27 known canonical descriptors and nine unknown signed variants.
- Independent checks covered 9,216 local assignments, 131,072 separator-count comparisons and 95,608 witness checks; nine malformed controls were rejected.
- Adaptive packet selection saved 12.62% aggregate paid bytes versus the fixed mode, excluding the shared bank/interpreter. Random streams rejected the stateful mode.
- This is address-stream compression over known descriptors, not a general CNF solver speedup or a proof of universal recognition.

Source records: [CIPC59 loop pilot](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC59-L-TRIADIC-LOOP-PILOT.md) · [CIPC59 address protocol](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC59-STATEFUL-ADDRESS-PROTOCOL.md) · [CIPC59 results](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC59-STATEFUL-ADDRESS-RESULTS.md).

### CIPC96 — virtual matrix boundary

The CIPC96 protocol defines a matrix-free addressed computation service for a separate 27-cell integer stencil kernel. It stores source factors/descriptors rather than allocating a dense output matrix, and generates requested room entries on demand. Its own protocol explicitly charges latent arithmetic for each requested cell and says that a full contraction needs a separate efficient algorithm. It is useful as an architectural precedent for address/room receipts, but it is **not** a SAT witness matrix and supplies no SAT retrieval evidence.

The native transport is [`native/src/http0_compute.rs`](../../native/src/http0_compute.rs). CIPC96's exact source and limits are recorded in the [historical virtual-matrix protocol](https://github.com/JesseBrown1980/P-NP/blob/ca56e94f413321e9115cf6c33650b60c37492455/research/collective-coin/CIPC96-HEBC-VIRTUAL-MATRIX-PROTOCOL.md).

### CIPC204 reuse rule

Treat CIPC56–59 as the finite-SAT baseline and reuse their authenticated banks, exact verifiers, counts, witness checks and address-stream artifacts. The new CIPC204 contribution is to pin and reuse the already-built Brown sphere mapping, integrate the existing SAT records, and measure usable capacity, decoder/retrieval behavior, collision/overflow handling and all end-to-end costs. Do not rerun the same synthetic distributions unless a changed hypothesis requires a new control. Only after the mapping passes should CIPC203's larger original weighted network be used as the next independent scale-up stimulus.

## 7. Next exact stimulus: CIPC203 original weighted SAT network

After mapping the CIPC56–59 SAT records through the already-built Brown sphere pipeline, use the already source-identified CIPC203 stimulus as the next larger weighted-network scale-up; do not substitute a different 3,200-byte tuple or an unrelated pilot.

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

### 7.1 Existing Brown sphere implementation — reuse it, do not redesign it

**Correction to the earlier draft:** the Brown sphere construction and its addressing machinery are existing project work. CIPC204 is not a proposal to invent a new 27-coordinate sphere or decide whether to use 48 views. Those structures have already been implemented and tested in the Asolaria / Matrix Law work.

The established implementation record includes:

- The nested 6 / 12 / 24 / 48 inward tetrahedral-chamber construction, with the 48 chambers generated from the canonical tetrahedral coordinate pattern.
- The 27-coordinate balanced-ternary / Pascal-modulo-three fold.
- The length-48 Pascal address/count construction, with aggregate counts distributed across nine endpoints.
- The 48 signed views in four families, retaining the orientation/channel information required to reconstruct labeled forms.
- A common fixed Brown center and the existing Brown free-center triple readout.
- A committed geometric membership audit of 2,304 chamber-membership checks, and native Pascal / 48-chamber implementation work.

Relevant source records already located:
- [Asolaria RIME 27 laws — source record and implementation inventory](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/laws/RIME-27-LAWS-operator-original-2026-07-23/STZ9.md)
- [The Radiated Slice — sphere and 27-cube source concordance](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/THE-RADIATED-SLICE.md)
- [Addressably Addressing — existing address/recompute architecture](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/docs/ADDRESSABLY-ADDRESSING.md)
- [RIME 27 law source](https://github.com/JesseBrown1980/Asolaria/blob/1c03dca255cd374ff7e6db19790c2317c1eb2c85/laws/RIME-27-LAWS-operator-original-2026-07-23/0UnM.md)

Therefore the earlier wording that the Brown sphere schema itself is missing is withdrawn. Do not rebuild or substitute the sphere, the Pascal fold, the tetrahedral chambers, or the signed-view families.

### 7.2 The actual CIPC204 integration obligation

The new work is to connect the already-built Brown sphere / tuple / address / freeze-and-play machinery to the existing SAT tuple banks and measure the resulting end-to-end behavior:

1. Identify and pin the canonical implementation files and receipts for the 27-coordinate fold, 48 chambers, signed views, Brown center, tuple registration, and address/retrieval functions. Reuse those exact sources.
2. Map CIPC56–59's existing authenticated SAT records into the existing tuple schema. Preserve the original variable registrations, orientation/channel labels, signed-view identity, and any center/free-space metadata.
3. Reuse the existing encoder, address generator, frozen bank and play/retrieval path. No parallel replacement implementation.
4. Measure the actual occupied states, reusable/shared structures, address width, serialized payload and retained metadata separately. Do not infer matrix capacity from chamber count, coordinate count, tuple count, or prefix count.
5. Run collision, round-trip, tamper, exact-fill and first-overflow controls against the existing implementation.
6. Charge seed/training, freeze, storage, address generation, lookup, play, decoding and independent witness verification. Report both cold-start and amortized costs.
7. Only after those checks pass on the existing CIPC56–59 corpus, run the same unchanged pipeline on CIPC203's original weighted network.

This is an **integration and end-to-end measurement task**, not a new sphere-design task. The capacity number relevant to CIPC204 is the measured usable capacity of the already-built implementation under the declared SAT record and resource model.

## 8. Link to the ABC prime-power work

The ABC surplus identity and its local p-adic certificates are exact arithmetic components. They may supply exact tuple fields or arithmetic predicates in a future encoding. They do not establish the SAT witness-retrieval algorithm, matrix capacity, or a P=NP result. Keep the ABC uniform bound OPEN and keep the complexity claim independently testable.

## 9. Acceptance gates

- **C204-SOURCE:** exact stimulus and all source hashes pinned.
- **C204-SCHEMA:** canonical existing tuple, matrix, address, decoder and overflow implementations pinned and their source/receipt identity verified; no replacement schema is designed.
- **C204-CAPACITY:** exact usable M_N and a checked capacity/overflow boundary.
- **C204-ENCODING:** injective or proved task-sound encoding; independent round-trip and collision controls pass.
- **C204-RETRIEVAL:** SAT witness retrieval and UNSAT decision are independently checked; all costs charged.
- **C204-SCALING:** increasing-size series with a proved polynomial bound, not just empirical timing.
- **FINITE-DOMAIN:** may be accepted only for the exact declared finite domain after all applicable gates pass.
- **STANDARD-P=NP:** remains OPEN until a uniform polynomial-time construction for unbounded input sizes is proved.

Current status: **BROWN SPHERE / ADDRESS ARCHITECTURE ALREADY BUILT; CIPC204 SAT INTEGRATION AND END-TO-END CAPACITY / RETRIEVAL MEASUREMENTS NOT YET ACCEPTED.**

## 10. Source links

- [Absolute tuple and omniroom codebook](ABSOLUTE-TUPLE-AND-OMNIROOM-CODEBOOK-20261211.md)
- [Tuple/room source registry](TUPLE-ROOM-SOURCE-REGISTRY-20261211.hbp)
- [CIPC203 original weighted network](CIPC203-ORIGINAL-COLOR-NETWORK.md)
- [CIPC169 original-network function DAG](CIPC169-ORIGINAL-NETWORK-FUNCTION-DAG.md)
- [CIPC-ABC-01 prime-power surplus specification](CIPC-ABC-01-PRIME-POWER-SURPLUS.md)


## 11. CIPC204 view-group identity guard

The native group comparison in `native/src/cipc204_view_group.rs` checks the 48 CIPC169/CIPC170 six-variable transformations against CIPC145's 48-element B3 action. Both are closed groups of order 48, but they are not isomorphic: the local six-variable group has four elements of order 12, while B3 has none. The complete order histograms differ. Therefore the CIPC203 registered local view IDs cannot be treated as B3 geometric view IDs by relabeling alone.

This does not invalidate either existing implementation. It means CIPC204 must use an explicit source-backed transport from the local SAT payload and registration into the existing three-coordinate B3/Pascal/chamber machinery. The transport must preserve the full function identity, weights, orientation, center/residual channels, and decoder, and must pass round-trip, collision, overflow, and independent witness checks. Do not infer a map from the shared number 48.
