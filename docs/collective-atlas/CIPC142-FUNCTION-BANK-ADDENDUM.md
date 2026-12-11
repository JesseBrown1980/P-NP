# CIPC142–149 collective function bank addendum

Historical function IDs FN-001–020 remain unchanged. This is a documentation-only register; native acceptance is separate.

## FN-021 — Row-oriented fixed-point Cholesky

- input: symmetric integer AQ, row radii, positive scale and shift
- algorithm: row-major triangular factor recurrence, floor quotient, binary-search integer square root
- evidence: 5/5 original D3P CHQ1 pieces; Rust 1.81 compiled with overflow checks
- source: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/blob/988811682899953041653b568ea4b1b0e37e2356/tests/cipc141_chq_independent.rs
- receipt: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/actions/runs/48611202346
- scope_limit: shared matrix assembly; original one-square verifier only; Clippy warning at original run

## FN-022 — Exact row residual positivity

- input: AQ, integer triangular L, row radii rr, tau, scale S
- identity: slack_i = S*AQ_ii - (LL^T)_ii - sum_{j!=i}|S*AQ_ij-(LL^T)_ij| - S*(rr_i+tau)
- evidence: five original 62-bit least slack values verified, minimum 4609735151533046376
- receipt: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/actions/runs/48611202346
- scope_limit: no independent validation of all radii or all correction assembly

## FN-023 — Reverse-Horner residue checksum

- input: ordered signed integer words w_0,...,w_(N-1)
- identity: Horner from last to first: h=3*h+w mod (2^61-1); equals sum w_i*3^i mod (2^61-1)
- evidence: 243 synthetic exact BigInt comparisons and five native source-bound CHQ1 comparisons
- receipt: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/actions/runs/48611202346
- scope_limit: checksum not cryptographic; separate SHA-256 required

## FN-024 — Ordered plaquette derivative and sparse bilinear contraction

- input: four oriented gauge links and registered transported columns
- algorithm: insert signed quaternion generators in ordered products; independently contract W^T H_p W by sparse column support
- evidence: Original hosted Wilson job PASS: 11664 plaquette entries, 4148640 projected Wilson entries, 9720 nonzero sign controls
- source: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/blob/d653053eb6b4002b6935de6c65174b2f1144dc7b/tests/cipc143_ordered_wilson.py
- scope_limit: shared source interval primitives, geometry and transported basis; face correction open
- receipt: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/actions/runs/48647273064

## FN-025 — Signed Pascal directional view registration

- evidence: 3,6,12,24,48 exact coordinate and multinomial weight diagnostics; 24 subset not composition closed
- source: docs/collective-atlas/CIPC145-PASCAL-SIGNED-VIEWS.md
- scope_limit: candidate coordinate views only; historical Pi unresolved; native and physical gauge-field tests pending

## Updated verification status

CIPC142 original matrix assembly plus independent native residual: 480/480 PASS (run 48647273064). CIPC148 projected face: 4148640 comparisons PASS (run 48654378277). CIPC147 two native tests passed within 118/118 Rust tests; full software gate initially rejected the JSON documentation extension. This Markdown register replaces that file without changing policy or legacy inventory. Full independent augmented assembly, uniform background, continuum and general P=NP remain open.

## FN-026 — Registered four-direction shadow reconstruction (CIPC155)

Source: native/src/collective_shadow.rs. On the affine ternary cube F3^3, choose one fixed slice coordinate. Each plane F3^2 has four projective line directions; through any point the four lines count that point four times and every other point in its plane once. Consequently x=(sum of four incident line sums - plane total)/3. The native observer, inverse and exact readback refuse nonintegral, out-of-range or inconsistent data. Three axial line-sum channels alone are insufficient: h=(1,-1,0) gives nonzero tensor h⊗h⊗h in their joint kernel. In fact any three direction partitions have at most 1+3*(9-1)=25 independent linear rows, so cannot determine arbitrary 27-cell data. Four suffice. The 48 signed coordinate views permute the three coordinate-plane direction sets; they are not 48 independent observation operators. All 13 projective directions have 117 line sums; four use 36, 69.23% fewer scalar measurements than this redundant baseline, not fewer than the 27 source cells. No compression or physical symmetry claim.

Independent local diagnostic used explicit line incidence (rather than native bin indexing): 363 rooms (120 generated from the pinned original matrix source formula, 243 nonlinear integer patterns), 29403 exact cell comparisons across three registrations, 39204 rejected single-entry shadow mutations, 1089 conflicting coherent view pairs rejected, 2187 incidence checks, 144 signed plane-set transformations. These are software diagnostics, not independently signed collective seats. Native acceptance pending for this new module.

## FN-027 — Reconcile independently registered observations

Source: native/src/collective_shadow.rs. Reconstruct each of two distinct registered coordinate-plane sets and compare all cells. Reject identical registrations, invalid individual views and disagreements. Two mutually consistent fabricated views can still pass: external source authentication is necessary. No cryptographic or Byzantine-security claim.

## FN-028 — Direct generating-rule inheritance on one 9-cell shadow (CIPC156)

Source: native/src/collective_shadow.rs. Each line-channel map is an additive homomorphism F3^3 → F3^2, so translation by d descends to translation by its projected d. For the original ternary Pascal increment rule M=T_x+T_y+T_z, P M = M_P P. One channel can be evolved directly with 27 integer accumulation updates rather than 81 for the complete 27-cell cube, when only that one channel is requested and already available. For all four channels the naive cost is 108, so no global acceleration claim. Independent local diagnostic: 27 non-affine patterns, three plane registrations, four channels, 9 and 20 forward steps, 5832 exact projected values agree. Squaring the axial-null tensor makes its line sums nonzero, rejecting an unjustified nonlinear projected rule. Forward evolution need not be invertible; no backward claim for this sum of translations. Historical Pi identities remain OPEN.

CIPC147 and CIPC150: native acceptance and independent archive check passed in run 48670064233, source commit f3fa8dd48c4b1a779af555679944f91c8ec59a83. New CIPC155–156 native gate separate. CIPC153 alternative augmented reconstruction failed its interval comparison (run 48670284668); prior all-480 residual replay and independent projected Wilson/face comparisons remain accepted in their stated scopes.

## FN-029 — Versioned signed chamber registration (CIPC157)

Native source: native/src/collective_reversible.rs. All six axis permutations and eight sign masks register the 27 addresses around Omega address 13. The 48 distinct bijections fix this center. The four-byte selector RF1 plus id binds a particular fixed algorithm version and registration; SHA-256 checks against an externally trusted digest. This is not a four-byte encoding of an arbitrary cube, solver or source history. The complete shared executable and initial state remain necessary.

## FN-030 — Reversible two-field lifting kernel

Let A be the sum of three registered coordinate translations, B the translation by the opposite of the first registered direction. On a pair of integer fields define u'=u+A v, v'=v+B u'. The inverse is v=v'-B u', u=u'-A v. These shears are exactly invertible wherever the checked arithmetic fits, independently of whether A or B is invertible. Do not claim inversion of the original single-field Pascal summation. Since a registered line-sum projection intertwines each translation, the same lifting identity acts directly on a pair of nine-cell shadows and admits the corresponding inverse.

## FN-031 — Freeze and Fischer bidirectional verification

Native implementation: Rule::freeze, Rule::thaw, Rule::cube, Rule::shadow. Independent integer incidence diagnostic run locally, using literal affine-line sets and tuple translations instead of the native address bins: nine deterministic non-affine paired patterns, 48 signed views, three slice registrations and four line channels per registration. Forward checkpoints 9 and 20: 186624 exact shadow-value comparisons. Reverse checkpoints 9 and 0: 186624 exact shadow-value comparisons. Covariance: 93312 exact full-cube coordinate comparisons. All passed. Distinct selector SHA-256 digests: 48. Rust tests additionally require 1536 one-bit selector mutations to fail against the original digest, reject invalid registrations and arithmetic overflow, and exact return to the initial state. Native run pending at this record. Local diagnostic used Python exact integers only, outside the repository and native acceptance path.

The prior CIPC155-156 full native workflow passed both jobs, 123/123 Rust tests, zero-warning Clippy and archive verification (run 48764130680, also documentation-head run 48764246570). CIPC157 is a candidate new reversible function derived from the existing Pascal translation law, not a recovery of the historical Pi/Anti-Pi/Anti-Anti-Pi formulas or a proven computational speedup. One paired nine-cell shadow uses 36 accumulation operations versus 108 for a paired full cube, when a shadow is already available and only that shadow is needed; all-channel replay costs more than one full cube. No inference about physical Yang–Mills covariance, source authenticity without an external anchor, arbitrary lossless compression, or general P=NP.

## FN-032 — Ternary composition of reversible function kernels (CIPC158)

Native source: native/src/collective_composed.rs. Use a two-by-two matrix over the convolution algebra of the 27-cell additive group, modulo prime 65521. Two impulse inputs recover the translation-equivariant kernel. Repeated cubing produces exact modular forward and inverse functions for 3,9,27,81,243 steps. The nine-cell quotient uses the same construction. The stored coefficients are reusable functions, not outputs of a particular input. A separate Python integer diagnostic formed literal tuple-coordinate convolution polynomials from the two shear identities and compared direct and inverse playback on six registrations and five levels: 3240 full paired-coordinate comparisons passed; 58656 coefficient products across both compilation directions. Native tests cover 48 registrations, five levels and three held-out inputs, targeting 77760 cube and 25920 shadow comparisons. Modular results are not unbounded integer recovery without sufficient independent CRT moduli and a proved magnitude bound. No runtime acceleration claim.

## FN-033 — Recover the generating map while preserving registration ambiguity (CIPC159)

Given known input shadows and output shadows, exhaust the 48 registered RF1 candidate rules and return every consistent label. Independent diagnostic on a non-affine paired probe: one selected shadow distinguishes 12 classes of four labels each; two selected shadows distinguish 24 classes of two labels each; the entire cube still distinguishes only 24 classes. The symmetric A translation sum and distinguished B direction explain why exchanging the other two original axes changes the geometric label without changing the generating map. Native test checks exact equality of two impulse kernels in each candidate pair, 7776 held-out coordinates, and rejection of a planted inconsistent observation. It is identification within a fixed finite candidate family, not discovery of arbitrary unknown functions. Do not infer a unique registration or hidden source from the observations alone.

CIPC157 complete native acceptance confirmed: both jobs PASS, 125/125 native tests, zero-warning Clippy, reproducible archive; run 48767844235. New CIPC158-159 tests are submitted separately. Historical Pi definitions and full independent augmented Yang–Mills interval reconstruction remain open.

## FN-034 — Bounded signed CRT inheritance (CIPC162)

Native source: native/src/collective_crt.rs. Generalize the composed cube kernel to bounded moduli. Five independently prime lanes 65521,65519,65497,65479,65449 give product 1204964463846332731259513. A sixth prime 65447 checks the reconstructed output. The forward lifting rule obeys ||u'||inf<=4B, ||v'||inf<=5B whenever both input fields are bounded by B, hence after n steps the output is bounded by B*5^n. Require twice that bound strictly below the CRT product and refuse invalid or overflowing inputs. For n=27 and B=498 the bound is 3710389137268066406250. Recover the unique signed representative, verify the extra residue and reject values outside the bound. This is a bounded forward exact integer reconstruction, not a compression of arbitrary integers. The extra lane is a residue witness, not an independently authenticated source or a guarantee against all coordinated corruptions. The native inverse tests replay the original exact lifting shears; the compiled inverse at the larger floors remains modular.

Independent local Python exact-integer diagnostic: three signed direction registrations, lengths 9 and 27, 324 reconstructed signed values matching direct gather evolution and 324 recovered initial coordinates via direct inverse (648 comparisons). Native held-out tests use three registrations and three patterns per floor, target 1944 coordinate checks; verify prime lanes and reject invalid ranges. Local diagnostic did not execute the sixth lane; that check is implemented in the new native kernel and awaits native verification.

## FN-035 — Extended modular ternary jump (CIPC164)

CIPC158 composition generalized to level 8 (6561 steps). Separate literal-coordinate convolution and sequential gather tests on one registration, seven floors 9 through 6561, passed 756 forward/inverse coordinate comparisons modulo 65521. Native extended test targets 972 comparisons over three registrations and the three new floors 729/2187/6561. The exact-integer CRT envelope is restricted to level 3 or below; it is NOT extended to 6561.

## FN-036 — Cost-aware cold/warm compiled PLAY (CIPC163)

Local independent Python diagnostic (not native timing, no timing claim for Rust). Both routes use precomputed tuple-coordinate routing and equivalent residue arithmetic; sequential gather versus convolution with nonzero kernel coefficients. Seven repetitions per floor, median integer nanoseconds, one fixed signed registration and one deterministic held-out pair. Compilation includes impulse construction and repeated cubing, excludes common geometry table preparation. Warm PLAY does not include compilation. All outputs compared exactly. Operations count sequential additions vs compiled coefficient multiply-accumulates; not equal-cost operations.

| steps | compile products | PLAY products | sequential adds | compile ns | warm PLAY ns | sequential ns |
|---:|---:|---:|---:|---:|---:|---:|
|9|1000|972|972|401488|106121|43836|
|27|2296|972|2916|662642|103357|126512|
|81|3592|972|8748|901453|104939|342458|
|243|4888|972|26244|1189960|105469|1068026|
|729|6184|972|78732|1427709|104108|3305621|
|2187|7480|972|236196|1637587|105840|9541415|
|6561|8776|972|708588|1974377|108544|28650283|

At 6561 steps the measured cold route is about 13.75 times faster and warm route about 264 times faster in this specific Python comparison. No universal speedup or native runtime claim. At 9 steps direct is faster even than warm PLAY. Native timing and repeated reuse on original held-out networks remain to be measured.

CIPC158–159: complete native and published archive jobs PASS, 127/127 Rust tests, strict Clippy, run 48769879208. New source head 6bba666ecfe98cb59bd5362fd359de6528cd9720, new run 48770577684. The existing atlas graph is preserved as a historical snapshot; this additive register is not yet a regenerated 3D graph. Pi/Anti-Pi/Anti-Anti-Pi historical formulas, original-network inheritance, and general P=NP remain open.

## FN-037 — Small modes generate long-distance functions on the unchanged cube (CIPC166)

Native source: native/src/collective_spectral.rs. The original two-field lifting rule is translation-equivariant on F3^3. Over the prime field 65521, omega=16673 is a nontrivial cube root of unity, omega^2=48847 and 27^-1=41254. For a frequency k, A(k) is the sum of three translation characters and B(k) is the character of the registered inverse first direction. The frequency operator is [[1,A],[B,1+A*B]], determinant one, with inverse [[1+A*B,-A],[-B,1]]. A full two-field 54-coordinate evolution therefore splits into 27 independent two-by-two blocks. Repeated cubing of the blocks preserves the source cube; increasing time floor does not increase the number of spatial cells.

Independent Python exact integer diagnostic used lexicographic tuple coordinates, explicit transform matrices, binary exponentiation and a separate sequential gather: two registrations, checkpoints 9,243,19683,59049, 864 forward/inverse comparisons PASS. Four planar line-sum direction annihilators each contain nine frequency indices, their union contains all 27, and their common intersection contains three. This is a frequency-coverage result for the registered affine-plane projections, not four independent copies of every mode. Native tests target 15552 comparisons against prior convolution on 48 views and 432 direct sequential/inverse comparisons at 19683 and 59049. Source commit 07ae7abd9dec3e279de47ea78489d52c4d8d440c; native run 48771237252 pending.

Operation bound for level 10: at most 4320 field multiplications in 27 modes x 20 two-by-two matrix multiplications x 8 scalar products, excluding phase construction. The implemented dense transforms and application require 3024 field multiplications plus 54 inverse normalization multiplications per PLAY (two fields, two 27x27 transforms, two-by-two application). Direct lifting requires 6377292 integer accumulations at 59049 steps. These are distinct operation types, not a measured native speedup. The spectral kernel contains 108 residues, the same number as the dense convolution kernel; this is a cheaper composition basis, not a reduction in stored residue count.

External comparison: OpenAI's October 25, 2026 revised preprint The Exponential Time Hypothesis is False states deterministic exact fixed-width k-CNF counting in polynomial space and subexponential time. https://github.com/openai/math/tree/main/preprints/The-Exponential-Time-Hypothesis-is-False-October-25-2026 . Its claim concerns variable-count asymptotics for arbitrary formulas; this fixed 27-cell experiment concerns time evolution of a structured translation-equivariant operator. No proof of a reduction from arbitrary SAT, refutation of ETH by this experiment, general P=NP result or cryptographic attack is asserted. Next test whether clause-local counting operators admit uniformly efficient shared structural representations, with full construction and verification costs, including adverse noncommuting and high-width instances.

CIPC162 corrected source 71fc87129f0c48e745a171ba745668cfabefb6d3: native tests, strict Clippy and locked build stage passed in run 48770783694; remaining acceptance stages pending at registration. No policy waiver.

## FN-038 — Eight generators for all local Boolean ternary relations (CIPC167)

Native source: native/src/collective_clause_chain.rs. For Boolean triples (a,b,c), the elementary boundary map E_(a,b,c) sends pair (a,b) to (b,c). The eight maps occupy distinct positions of a 4-by-4 matrix. Every allowed/forbidden relation on three Boolean variables is the sum of a selected subset of the eight matrices; there are exactly 256 possibilities. A three-distinct-variable clause excludes one assignment, and multiple clauses in the same window exclude the union of their forbidden assignments. The registration uses the existing native DIMACS Cnf representation and refuses unsupported clauses instead of dropping constraints. An independent local Python integer diagnostic compared all 256 relations against a separate direct state-extension implementation: 4096 boundary entries passed. Twenty-seven varying eight-variable formulas were also compared with exhaustive Boolean assignments: 432 additional boundary entries passed. Among 100 ordered pairs drawn from masks 0,1,2,4,8,16,32,64,128,255, 72 differ when multiplication order is reversed. This is an explicit reason to preserve the order of the generating functions, not an assumption of translation symmetry. The native suite repeats the tests against original-clause exhaustive evaluation.

## FN-039 — Ordered boundary-operator composition on bounded-width CNF (CIPC168)

Use the original overlapping two-bit boundary. The product of successive four-by-four nonnegative integer matrices gives all 16 conditional endpoint counts; unrestricted first and last pairs yield the exact total by summing all entries. Store the complete ordered local-relation word and its boundary operator, not a single input's answer. Compose by three-way recursion and reuse exact matching children. Independent Python diagnostic: train motif [1,2,4] at 3,9,27,81 windows, counts 24,854,38739578,3616262221991210370374; all 64 boundary entries match direct state-extension. Nonzero products respectively 37,128,128,128, after incremental bank construction. A mixed word, a changed local relation, and an unrestricted word at 81 windows give counts 2594179344585882018981,3937607168724837568915,9671406556917033397649408; 48 more boundary entries match. These are generated clause networks, NOT the original archived w28 tensor networks or arbitrary SAT.

## FN-040 — Hold-out function inheritance and cost-accounted bank (CIPC168)

Fresh training bank: three length-27 words, formed by repeating motifs [1,2,4], [8,16,32], [64,128,1]. Independent Python test built 17 operators using 817 nonzero coefficient products, 30 lookups (13 reused), logical key-plus-table payload 4477 bytes. All 27 ordered three-block concatenations were distinct length-81 words, with 83 Boolean variables each. All 432 output boundary entries matched the independent sequential state-extension oracle, with 27 distinct total counts. Each held-out top-level word was new (27 builds, 81 reused children, 108 lookups); 3456 nonzero coefficient products, plus 4374 key bytes examined as logical lookup lengths. Sequential oracle used 60021 nonzero additions across all four incoming boundaries. Including training yields 4273 nonzero coefficient multiply-accumulates. These are DIFFERENT operation types, not a measured speedup. Counts exclude CNF registration, allocation, hash/tree lookup internals and wall time; payload excludes Rust object overhead. Final bank 44 entries / 13576 logical payload bytes. No complete held-out answer was loaded. The native test reproduces these exact counters and rejects a dense 16-variable all-triples CNF as out of the supported locality class. The dense case is not established hard for other methods. Model cap 120 variables, 8192 clauses, 8192 bank entries; checked u128 matrix arithmetic. Nonlocal, repeated-variable, other-arity and empty clauses are HOLD rather than misreported zero. The boundary dimension is constant only because the registered input topology has bounded pathwidth; no arbitrary-CNF or ETH complexity claim.

CIPC162 corrected native workflow 48770783694 completed both jobs successfully. CIPC166 spectral native test/strict-Clippy/locked release build stage passed on run 48771237252; remaining acceptance stages not yet observed. CIPC167–168 source module is added on branch research/cipc142-function-bank-addendum, with distinct held-out compositions at commit 59b5b0bd7279e05e3369f657781ec960075428c5; new full acceptance pending. Independent diagnostics executed locally with exact Python integers outside the native runtime. Earlier original-network CIPC132–136 reported no dependable speed improvement; the current constrained experiment does not replace those findings. Next: generalize boundary registration to authenticated original tensor-network graphs, preserve noncommuting order, compare width and total construction/PLAY costs against direct elimination, and regenerate the collective atlas. Historical Pi definitions and independent augmented Yang–Mills assembly remain unresolved.

## FN-041 — Shared registered Boolean function DAG (CIPC169)

Source: native/src/collective_boolean_dag.rs. Reduced ordered decision functions with explicit boundary and local registrations; intern (level,low,high), share mathematical subfunctions across different components and evaluate new integer weights without stored numeric answers. Authenticated original production inputs: all 1179 local components across 3 w28 and 1 w48. 9432 ordinary/weighted boundary comparisons match independent enumeration. First-network training bank covers 15028/24962 held-out nonterminal-node occurrences, 60.20%; no complete held-out root already present in the cumulative bank. 8794 shared node records versus 30704 separate component occurrences, 71.36% fewer node records (not bytes or runtime). All 3 complete original w28 counts reproduce exactly by integer factor elimination; w48 local only, unchanged boundary width and no coverage advancement. New native tests pin four original registered sample components with weighted PLAY and controls. Full source diagnostic is separate Python integer evidence; native acceptance pending. [Full source identity and results](CIPC169-ORIGINAL-NETWORK-FUNCTION-DAG.md).

CIPC166 spectral full native and published archive jobs PASS, run 48771237252. CIPC167–168 distinct held-out source run 48772134118 completed both acceptance jobs successfully. CIPC169 native source pending. No new arbitrary-SAT complexity theorem or continuum promotion.

## FN-042 — Signed local registration selection with transported weights (CIPC170)

Native source collective_boolean_dag.rs, compile_registered / play_registered. Test 48 restricted internal registrations per component with two external variables fixed. Choose fewest fresh shared nodes, then local node count and id, retaining registration for weighted PLAY. Source-bound independent integer diagnostic: all 1179 original components, 56592 candidate registrations, 301824 pointwise and 9432 ordinary/weighted boundary checks PASS. Shared bank 5577 vs8794 fixed-register nodes, 36.58% fewer; 81.84% fewer than30704 separate fixed-register nodes. First-bank inheritance 14836/23661=62.70%. Metadata and selection overhead excluded; no global optimum, byte or speed claim. CIPC171: 384 boundary-plan trials no improvement over existing min-fill; three exact original w28 counts reproduced, full w48 contraction open. [Results and limitations](CIPC170-171-REGISTERED-DAG-AND-BOUNDARY-PLANS.md). CIPC169 native complete PASS run 48773179955; CIPC170 native pending. Historical atlas graph not regenerated yet.

## FN-043 — Scalar-normalized global boundary block functions (CIPC174)

Source native/src/collective_boundary_functions.rs. Primitive block functions share exact normalized coefficients, scalar and ordered registration; random access and checked weighted sums in bounded u128. Original arbitrary-precision diagnostic verifies 1179 local factors and 23893912 candidate boundary coefficient checks, another 3413949 selected serialized round-trip checks, all three full w28 counts, first three w48 elimination steps. Actual serialized payload 32726988 vs62947853 fixed-width bytes (48.01% smaller); w48 partial only. Dense contraction precedes compression, not peak RSS or solver speedup. Native acceptance pending. [Source results](CIPC174-GLOBAL-BOUNDARY-FUNCTIONS.md). Prior CIPC170 native complete PASS run 48773988150. Bitcoin experiments separate, no change to main original-network research scope. Atlas graph and full w48 contraction remain open.

## FN-044 — Direct registered primitive boundary contraction (CIPC175)

Source native/src/collective_boundary_functions.rs, eliminate_registered. Exact restrict, normalize, multiply shared primitive block functions, transport scalars, sum eliminated-variable branches and intern output directly. Original arbitrary-precision diagnostic: 89 matching intermediate tensor stream SHA-256 receipts covering 8656829 positions; three complete w28 counts match; w48 five steps through width22, next width26 HOLD. Three-run median w48 matched partial workload 3.099s packed vs8.105s dense, 121736 vs1118204 KiB peak process RSS (2.615x,89.11% reduction). w28 slower, despite reduced RSS. Native bounded u128 candidate and original first-bucket tests pending; native width20 cap is distinct from Python width22. Prior CIPC174 full native PASS run48776391816. [Full evidence and scope](CIPC175-DIRECT-BOUNDARY-CONTRACTION.md). No complete w48 or general SAT result; atlas graph regeneration outstanding.

## FN-045 — Recursive separable boundary functions (CIPC177–178)

Native source collective_separable_boundary.rs, exact sum of normalized unary products, restrict pair or inherited function before composition, checked u128 with explicit term/work caps. Independent arbitrary-precision original w48 replay: 16/48 eliminations, maximum width36; width26 four terms, width36 4096 terms; latest width32 65536 terms, 127014 independently enumerated interior assignments match entire term dictionaries. Equivalent cardinalities not individually evaluated; first five dense stream digests match. Peak RSS 656480 KiB and elapsed 10742643373 ns in one run including verifier. Next interior17 HOLD. No matched width36 baseline, no full count or general complexity claim. Native width26 fixture and 729 coordinate checks submitted; native acceptance pending. [Source certificate](CIPC177-178-SEPARABLE-BOUNDARIES.md). FN044 full native acceptance PASS run48777563199. Atlas graph remains historical.

## FN-046 — Conditional boundary generating functions (CIPC179)

Native source collective_conditional_boundary.rs. Restrict crossing factors at selected boundary bits, preserve original factor ownership, compile and PLAY an inner-only elimination plan. Original arbitrary-precision diagnostic: 48 symbolic prefix plans, 60 verified queries through step30 (27 explicit term comparisons), nine source-scalar controls. At step16, 1252 original coefficient slots plus plan/registration replace 65536 expanded terms; inner width5, 211 output cells per query. Nine-query median 2.553ms compiled vs2199.673ms explicit term evaluation, 861.61x for this matched diagnostic, not a general speedup. Full step48 plan still width36, not executed; no new full w48 slice coverage. Native width26 original 729-probe candidate pending. [Evidence and limits](CIPC179-CONDITIONAL-BOUNDARY-GENERATORS.md). FN045 complete native acceptance PASS run48780215261. Atlas graph remains historical.

## FN-047 — Dependency-scoped incremental conditional PLAY (CIPC182)

Exact dependency masks, recompute changed inputs and downstream contraction messages, preserve immutable plan identity and invalidate on arithmetic failure. Original w48 277 forward/reverse comparisons per repetition across five checkpoints through step30, 15 independently ordered source probes; 5198 vs4098 contractions, 5975239 vs5681167 output cells. Step16 median 38.13 vs22.43ms; step30 993.79 vs1015.20ms (negative speed result). Native candidate pending, FN046 accepted run48781743503. [Evidence and scope](CIPC182-INCREMENTAL-BOUNDARY-PLAY.md). No new w48 full count, general complexity proof or atlas regeneration.

## FN-048 — Dependency-cost observation scheduling (CIPC183)

ConditionalPlan::schedule retains the exact observation set and first address; nearest-neighbor and up to nine segment reversals minimize a conservative predicted output-cell cost. Five original w48 checkpoints, 277 forward/reverse queries; scheduled cells 5659967 vs5681167 Gray incremental, exact predicted/actual counters. Planning charged separately; no global optimality claim.

## FN-049 — Planned projected intermediate message bank (CIPC184)

ConditionalPlan::message_bank uses immutable plan-step ID and masked boundary assignment as exact key, frequency-based admission with 262144 retained scalar slot cap, excludes final scalar answers. Four arms x three repetitions x277 queries =3324 exact comparisons, 15 independently ordered source checks. Planned bank 4932099 computed cells (13.19% fewer than Gray incremental), 3360 hits, zero evictions. Width18 gains work reduction but not robust elapsed speedup. Native bounded u128 candidate pending; Python diagnostic separate. [Evidence and limits](CIPC183-184-SCHEDULED-MESSAGE-BANK.md). FN047 complete native gate PASS run48782654678, merged main fcdf763. Full independent w48 count and general complexity proof remain open; historical atlas not regenerated.

## FN-050 — Exact cutset boundary contraction (CIPC185)

CutsetPlan partitions interior assignments without omission; fixed factors become scalar weights, remaining factors enter reusable conditional contraction. Original w48 checkpoints30,32,34 independently verified one exact query each. Width18/20/22 reduced to16, with4/16/64 branches; total output-cell work slightly increases. Maximum table at checkpoint34 is64x smaller, not a measured RSS or speedup claim. Native checked-u128 candidate pending.

## FN-051 — Bounded modular conditional and cutset PLAY (CIPC185)

Exact residue evaluation modulo a validated ring size2..=u32::MAX. Nine source-diagnostic residue comparisons pass on three original conditional queries. Not full CRT reconstruction; no independent full w48 coverage. Native candidate pending. [Evidence and scope](CIPC185-CUTSET-RESIDUE-PLAY.md).

## FN-052 — Source-bounded nonnegative CRT reconstruction (CIPC188–189)

Exact source GCD scale and upper bound choose sufficient pairwise-coprime modular lanes before knowing final answer. Original w48 selected checkpoints30,32,34: 103 calculated reconstruction residues, three independently ordered witness residues, three complete exact values of 841,868,898 bits match prior arbitrary-precision results; 109 incorrect reconstruction controls rejected. Native bounded 2048-bit reconstruction candidate with original normalized fixtures, acceptance pending; full native source-bound contraction remains outstanding. [Evidence, prior art and scope](CIPC188-189-CERTIFIED-CRT.md). No novelty claim for CRT or modular contraction, no full w48 count.

## FN-053 — Wide source mini-bucket sum/max bound (CIPC190)

Source-bound CRT chooses fewer lanes via exact nonnegative mini-bucket inequalities. Original w48 selected checkpoints30,32,34: bound bits1041/1087/1131 to773/807/844; fresh reconstruction lanes103 to78, three separately ordered witness lanes, all three exact values recovered and84 controls rejected. Native 2048-bit bounded source-bound candidate pending.

## FN-054 — Shared-topology modular lane batching (CIPC191)

Python integer diagnostic only: 192 residue comparisons, matched eight-lane workload on three checkpoints, two repetitions; eight-lane median1.18x/1.33x/1.56x vs separate lanes, two-lane slowdown. Distinct numeric residue per prime; native batched implementation outstanding. [Evidence and limits](CIPC190-191-TIGHT-BOUNDS-AND-LANES.md). No full w48 recovery or general complexity claim.

## FN-055 — Primitive unary modular messages (CIPC192–193)

Python diagnostic only. 240 residue comparisons; planned normalized-message admission gives304 hits per sweep and1.30% fewer output cells; complete primitive patterns remain distinct, LRU no hits, checkpoint36 HOLD at47,974,144 cells. No general speedup.

## FN-056 — Gap/radical prime pair registration (CIPC194)

For p<q prime, d=q-p, R=rad(pdq), recover p from d and R/rad(d)=pq by exact quadratic inversion. 9999 sieve-generated adjacent pairs and35 actual CRT-prime pairs recovered, despite repeated gaps. Radical supplies extra information; no general abc conjecture or absolute shtuka claim. Native candidate pending. [Evidence and limits](CIPC192-194-PRIMITIVE-MESSAGES-AND-PRIMES.md). FN053 native gate PASS run48790257068.

## FN-057 — Ordered prime-group registration (CIPC195)

Retain adjacent gap vector and endpoint abc radical; reconstruct endpoints then interior primes. 59,904 small prime windows at sizes3,6,9,12,24,48 exactly recovered; six actual CRT lane groups recovered. Endpoints alone ambiguous. Native bounded candidate pending.

## FN-058 — Hierarchical CRT composition (CIPC196)

Associative exact coprime congruence composition; 84 replays of six previously verified w48 receipts under seven tree arities and reversed lane order,181 single-residue controls rejected. No new contractions or measured speedup. Native bundles of1..3 lanes pending acceptance. [Evidence and limits](CIPC195-196-PRIME-GROUP-CRT.md). No proof of abc, absolute shtuka identity or full w48 count.

## FN-059 — Cubic phase registration of Trime unit cells (CIPC198)

Candidate mathematical bridge, not recovered historical formula. The 18 units modulo27 split into three classes of six via e(2^j)=j mod3; 324 unit-pair checks passed in independent integer diagnostic. Actual repeated14-prime gap pattern has identical mod3 signs, opposite mod4 signs, and cubic phase offsets [0,7,7], rejecting uniform rotation. Native candidate pending. [Evidence and scope](CIPC198-TRIME-CUBIC-PHASE.md). No new w48 contraction or absolute shtuka claim.

## FN-060 — Recursive Trime unit coordinates (CIPC199)

Unique sign and ternary exponent on units modulo3^k, exact recursive digit lift and multiplicative composition. 59048 unit reconstructions in earlier diagnostic; native candidate pending.

## FN-061 — Exact color coordinates for all radial levels (CIPC200)

Extend with valuation and canonical zero, 9840 roundtrips,180153 multiplication comparisons,9832 opposite checks. Native candidate pending.

## FN-062 — Direct color-field orbit registration (CIPC201)

Full grid is the representation; implicit geometry instead of separate cell IDs. 81 affine fields yield27 canonical classes,81 irregular views yield one canonical class, all162 restores and6561 action composition checks passed in synthetic integer diagnostic. Keep restoring action and ambiguity count. Native candidate pending. [Evidence and complete generator taxonomy](CIPC199-201-COLOR-FIELD-GENERATORS.md). FN059 full native acceptance PASS run48794806692. No full w48 count or absolute shtuka identification.

## FN-063 — Executable nine-cell color-rule identity (CIPC202)

Total ternary rules equivariant under uniform phase shift are exactly F(a,b,c)=a+H(b-a,c-a). All19683 nine-cell rules,1594323 identity checks,9801 composed-rule comparisons and18 tamper refusals passed in independent exact diagnostic. Composition inherits equivariance and needs nine rather than27 output cells. Native candidate pending; prior FN060–062 full native gate PASS run48796350697. [Evidence, original Identity Kernel Registry connection and limits](CIPC202-COLOR-RULE-IDENTITIES.md). No arbitrary amplitude recovery, w48 count or general complexity claim.

## FN-064 — Registered relative-color CNF evaluation (CIPC203)

Exact ternary Kleene gates with shared reference; complete Boolean assignments retain separate checked integer weights. Original1179 components,301824 truth cells,1207296 reference comparisons,9432 ordinary/weighted counts all pass. Four original fixtures exhaust26244 partial states;6545 unknown states have no satisfying completion. Direct palette-table diagnostic53.70x slower than packed bitmask baseline, not a SAT speedup. Native candidate pending; FN063 native gate PASS run48804634428. [Evidence and limits](CIPC203-ORIGINAL-COLOR-NETWORK.md). No new full w48 count.
