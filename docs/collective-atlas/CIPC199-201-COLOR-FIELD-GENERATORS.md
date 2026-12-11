# CIPC199–201 — From Trime coordinates to direct color fields

2026-12-11. Historical motivation: July 2026 Combined Book of Laws, Law10 (Trime units), Laws11–12 (CRT/Rime tracing), Turn0031 voice-00.md:825 (three prime colors and opposites, 6/12/24/48 pyramid passes, Unified Omega OmniBit). Original Anti-Prime/Anti-Anti-Prime and Pi formulas remain unrecovered. New constructions are candidates, not an identification with an absolute shtuka.

## FN060: recursively lifted unit coordinates
For m=3^k, every unit has unique n=(-1)^s 4^j mod m, s in {0,1}, 0<=j<3^(k-1). The congruence 4^(3^(l-1))=1+3^l mod3^(l+1) follows by induction and proves the order. At the lift from floor3^l to3^(l+1), choose sign s from n mod3, let a=(-1)^s*n, and d=(a-4^j) mod3^(l+1). Set j'=j+3^(l-1)*(d/3^l). Unit multiplication XORs signs and adds exponents modulo3^(k-1); inversion negates j; reduction retains low trits. FN059 cubic phase is2j mod3. Earlier separate integer diagnostic reported59048 reconstructions,29524 nonunit refusals,413336 products and59046 reductions across k=1..10. Native k<=20 candidate commit72f0a680bf5bb7809c3d700b3c831d8ad9ed216d; acceptance pending.

## FN061: color coordinates for every residue
Write nonzero n=3^v*u, then encode u by FN060 on floor k-v. Zero has canonical (k,0,0). Multiplication adds valuations, XORs signs and adds exponents modulo3^(k-v-w-1) when v+w<k; otherwise zero. Opposite flips sign. Visual colors are a suggested convention; hue alone is not injective. Exact integer diagnostic over k=1..8 using enumerated powers and independent repeated-squaring decode:9840 roundtrips,180153 multiplication checks (all pairs k<=5,12 fixed multipliers above),9832 nonzero opposite checks,6560 unit inverse checks. All passed. Floor27 has radial counts18,6,2,1. Native candidate commit4d54efc4b36c000d28ef275604634cde730cd2a5; acceptance pending.

## FN062: direct color field, not separate numerical PID per cell
User correction: the full color grid is the representation. Fixed spatial order on F3^3 supplies implicit cell positions. Define field F:F3^3 -> {0,1,2,absent}, where the three phases are exact palette symbols and absent is distinct from phase0. Action T_(a,d)F(x)=F(x-a)+d mod3 on supported cells, moving absent cells with the same translation. Action composition is addition in F3^4, inverse is negation. Canonical FREEZE selects the lexicographically least field across81 actions; retain one restoring action and the multiplicity of minimizers. PLAY applies restore and checks canonical field and multiplicity. A valid but altered restore can represent a different member of the orbit: not authentication; source digest needed for identity. The full palette pattern still carries information; no compression or general arithmetic equivalence implied. An absent-state encoding is proposed and not required for all fields.

Independent integer JavaScript diagnostic (tool isolate, no Node added to native repository): all81 affine fields F(x)=l.x+c collapse to27 distinct canonical fields, each has27 minimizing registrations, all81 restore exactly. Irregular F(x,y,z)=xy+z+x mod3 with cells0 and5 absent has81 distinct translated/recolored views, all canonicalize to one field with unique restoring registration and restore exactly. All6561 ordered action compositions checked on the irregular fixture. Synthetic fields only; no original w48 execution, arbitrary SAT speedup, or proof that a field of phase-only symbols preserves amplitudes. Native candidate collective_color_field.rs commit ebb349cf5a13826740efced35b2f9c0df90db836, module registration720872d598eba19fa76765c7b8790365fbe120c0. Acceptance pending. FN059 prior native gate48794806692 completed both jobs successfully.

## Generator taxonomy
All62 registered specifications are accounted for exactly once by primary purpose. Historical FN001–020 from [pinned historical bank](https://github.com/JesseBrown1980/P-NP/blob/0a4acc22a3cf75d2e17a9b0f94d9414db7df0849/docs/collective-atlas/function-bank.html); FN021 onward from [addendum](CIPC142-FUNCTION-BANK-ADDENDUM.md). This is an organizing taxonomy, NOT a proved minimal generator set or dependency DAG. Preserve each original evidence status; no promotion by classification.

### Coordinate registration and complementary observations (14)
- FN-001 — Order-three projective inverse registration
- FN-002 — Normal-coordinate chart
- FN-003 — Tripled shadow reconstruction rank
- FN-004 — Canonical Boolean factor orbit
- FN-009 — Relative-axis instruction transfer
- FN-011 — Dependency-connected relative-axis interfaces
- FN-015 — Prebound target registration
- FN-025 — Signed Pascal directional view registration
- FN-026 — Registered four-direction shadow reconstruction (CIPC155)
- FN-027 — Reconcile independently registered observations
- FN-029 — Versioned signed chamber registration (CIPC157)
- FN-033 — Recover the generating map while preserving registration ambiguity (CIPC159)
- FN-042 — Signed local registration selection with transported weights (CIPC170)
- FN-062 — Direct color-field orbit registration

### Reversible evolution and operator composition (6)
- FN-028 — Direct generating-rule inheritance on one 9-cell shadow (CIPC156)
- FN-030 — Reversible two-field lifting kernel
- FN-031 — Freeze and Fischer bidirectional verification
- FN-032 — Ternary composition of reversible function kernels (CIPC158)
- FN-035 — Extended modular ternary jump (CIPC164)
- FN-037 — Small modes generate long-distance functions on the unchanged cube (CIPC166)

### Arithmetic, residues and phase coordinates (11)
- FN-008 — Prime-local quadratic Frobenius family
- FN-023 — Reverse-Horner residue checksum
- FN-034 — Bounded signed CRT inheritance (CIPC162)
- FN-051 — Bounded modular conditional and cutset PLAY (CIPC185)
- FN-052 — Source-bounded nonnegative CRT reconstruction (CIPC188–189)
- FN-056 — Gap/radical prime pair registration (CIPC194)
- FN-057 — Ordered prime-group registration (CIPC195)
- FN-058 — Hierarchical CRT composition (CIPC196)
- FN-059 — Cubic phase registration of Trime unit cells (CIPC198)
- FN-060 — Recursive Trime unit coordinates
- FN-061 — Exact color coordinates across radial levels

### Exact factor-function contraction (10)
- FN-005 — Scope-only contraction plan
- FN-013 — Executable relative-axis kernels
- FN-038 — Eight generators for all local Boolean ternary relations (CIPC167)
- FN-039 — Ordered boundary-operator composition on bounded-width CNF (CIPC168)
- FN-041 — Shared registered Boolean function DAG (CIPC169)
- FN-043 — Scalar-normalized global boundary block functions (CIPC174)
- FN-044 — Direct registered primitive boundary contraction (CIPC175)
- FN-045 — Recursive separable boundary functions (CIPC177–178)
- FN-046 — Conditional boundary generating functions (CIPC179)
- FN-050 — Exact cutset boundary contraction (CIPC185)

### Resource-aware reuse and bounding (9)
- FN-010 — Adaptive compiled instruction groups
- FN-036 — Cost-aware cold/warm compiled PLAY (CIPC163)
- FN-040 — Hold-out function inheritance and cost-accounted bank (CIPC168)
- FN-047 — Dependency-scoped incremental conditional PLAY (CIPC182)
- FN-048 — Dependency-cost observation scheduling (CIPC183)
- FN-049 — Planned projected intermediate message bank (CIPC184)
- FN-053 — Wide source mini-bucket sum/max bound (CIPC190)
- FN-054 — Shared-topology modular lane batching (CIPC191)
- FN-055 — Primitive unary modular messages (CIPC192–193)

### Matrix and gauge certificate applications (12)
- FN-006 — Gram-relative certificate transport
- FN-007 — Normalized chord bound
- FN-012 — Face projection and low-rank update
- FN-014 — Numerical face Jacobian
- FN-016 — Numerical crossing bounds and rank update
- FN-017 — Gradient shares and second-jet face corrections
- FN-018 — Reference-local inverse perturbation
- FN-019 — Original transported tree-zero basis
- FN-020 — Exact fixed coordinate metric
- FN-021 — Row-oriented fixed-point Cholesky
- FN-022 — Exact row residual positivity
- FN-024 — Ordered plaquette derivative and sparse bilinear contraction

Next: prove exact registered field operations for the actual function interfaces; preserve support, amplitudes and phase offsets where needed; compare full storage including restoration metadata; test holdout source networks. Full w48 count and independent fan-in, general P=NP, continuum Yang–Mills and absolute shtuka identification remain open.
