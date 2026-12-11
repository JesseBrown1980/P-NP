# ABC, Brown readout, shadow and color-rule consolidation review

Review date: 2026-12-11. Reviewed against `main` at `17a2fca94c9d0aec2d2169d0c427cb642ddf9225`. This is a consolidation of existing source records and native acceptance receipts, not a new mathematical experiment.

## Executive finding

The ABC / two-known-one-recoverable observation is already represented in the original Brown free-center readout. The color-rule identity in CIPC202 is a related but distinct invariant. CIPC203 has already carried the color rules into original weighted SAT factor components and compared them with the existing Boolean implementation.

Do not repeat a small three-value demonstration or treat the color palette as a replacement for the complete signed/integer state. The useful unresolved work is integration with the existing Boolean function DAG and measured reuse under full cost accounting.

## 1. Exact Brown reconstruction: the ABC rule is already present

For an integer triple ((A,B,C)), the original `relic::freeze_triple` records

```
S      = A + B + C
deltaA = 3A - S
deltaB = 3B - S
deltaC = -deltaA - deltaB = 3C - S
```

and reconstructs each component as ((S+delta_i)/3), rejecting nonintegral or inconsistent readouts. This is an injective readout, not merely a projection.

On the zero-sum slice (S=0), the rule reduces to

```
C = -(A + B)
```

Thus the user's example, scaled by three, is exactly ((A,B,C)=(2,-1,-1)), with sum zero. Knowing any two components determines the third on this slice. Outside that slice, the sum (S) must be retained; two components alone do not determine the third unless (S) is also known.

The source implementation tests all 27 balanced-ternary triples and exact reconstruction. It also includes a negative example showing that intensity-like quantities are not injective: distinct triples can share a reduced invariant. See `native/src/relic.rs`.

## 2. Shadow lineage: distinguish complete line channels from ordinary axial projections

CIPC155's `collective_shadow.rs` does not rely on only three ordinary axial sums. It records four registered line-sum channels for each chosen axis of the 3×3×3 cube. The exact reconstruction formula recovers all 27 cells from one such four-channel observation; `reconcile` then checks agreement between two independently registered planes.

The negative control is important: the three ordinary axial projections have a nonzero ghost cube with the same projections as zero. A nonlinear operation can distinguish that ghost from zero, so an operation on a reduced shadow is valid only when it descends to the represented information.

The native test corpus records 363 rooms, 29,403 reconstructed cell values, 39,204 single-entry mutation rejections and 1,089 independent-registration comparisons. CIPC156 separately checks that the registered line channels evolve under the three positive coordinate increments, with 5,832 matched channel comparisons and a nonlinear ghost counterexample.

## 3. Older Omega PRs: preserve their distinct evidence, do not merge stale branches unchanged

### PR #67 — five reversible views of one synthetic quadratic rule

- 20 distinct training states are shown through five reversible RNQ presentations (100 training pairs).
- Seven complete source states are held out; the sixth view is never used for fitting.
- The fit from one view alone produces exactly the same coefficients as the five-view fit.
- Seven held-out predictions and 280 original-operator portability checks pass.
- The reported 600-byte versus 120-byte figures are raw symbol-payload counts before framing, model, verifier, witness, and compute costs; they are not a demonstrated compression ratio.
- Scientific interpretation: useful no-information-gain control for bijective re-presentations, not independent evidence and not a P=NP result.

The original PR #67 workflow #44915388514 passed on its historical head. Its branch is now 180 commits behind current `main`; retain it as a historical source record and do not merge the old code as-is.

### PR #69 — independent behavioral observations of an opaque 27-symbol alphabet

- Three synthetic hidden label permutations are learned from genuine action observations under a declared commuting order-three action structure.
- 23 independent edges leave six compatible bijections; the 24th leaves two; the 25th identifies one.
- Each fixture predicts 56 unobserved transitions; all 168 held-out transitions across three fixtures are correct.
- The direct and three-view arms receive the same independent source observations. The reversible RNQ views add zero independent source information.
- The Brown signed-difference witness reconstructs all 27 triples in each fixture (81 total).

The original PR #69 workflow #44929648027 passed on its historical head. Its branch is also 180 commits behind current `main`; preserve it as a distinct behavioral-identification experiment, but do not merge the old code as-is. Its unique contribution is the independent-observation schedule, not the reversible view copies.

## 4. CIPC202 — exact diagonal color equivariance

For total rules (F:mathbb F_3^3	omathbb F_3), CIPC202 imposes

```
F(a+t,b+t,c+t) = F(a,b,c)+t
```

for every (tinmathbb F_3). Setting (t=-a) gives

```
F(a,b,c) = a + H(b-a,c-a)
```

where (H) is an arbitrary nine-cell table. Conversely, every such table defines an equivariant rule. There are exactly (3^9=19,683) such rules, compared with (3^{27}) unrestricted total ternary rules.

Composition preserves the equivariance, so the composed rule can be evaluated on nine normalized cells and expanded when needed. The exhaustive diagnostic checked 19,683 rules, 531,441 expanded values and 1,594,323 equivariance comparisons. This is an exact finite algebraic identity and a compact representation of this restricted family; it is not a claim that arbitrary three-input rules are equivariant or that computation is three times faster.

This diagonal-shift identity is not the same statement as (A+B+C=0). The zero-sum condition belongs to the Brown triple slice; diagonal equivariance is a rule-family constraint. They can be composed, but must not be conflated.

Native acceptance is no longer pending: workflow #48804472213 (run 697) completed both the Rust 1.81 / strict-Clippy job and the independent published-evidence check successfully on the registered CIPC202 source.

## 5. CIPC203 — original weighted factor-network application

CIPC203 applies the relative-color gate rules to the authenticated original factor corpus:

- 1,179 local components, each with eight registered variables (two boundary and six summed).
- 301,824 relative truth cells agree with the original bitmask evaluator.
- Four reference configurations add 1,207,296 exact truth comparisons.
- All 4,716 ordinary boundary values and all 4,716 weighted boundary values match the independent source calculations.
- The partial-state test correctly treats color 2 as conservative UNKNOWN, not as evidence that a satisfying completion exists. In 6,545 unknown cases, no satisfying Boolean completion exists.

The performance comparison is a decisive negative result for the current explicit color-table route: median 548.766440 ms versus 10.219416 ms for the bitmask route, about 53.7× slower on the recorded local workload. Keep bitmask / Boolean-DAG truth generation as the fast path; color rules currently provide an exact alternative interface, not an acceleration.

Native source checks were added in commits `b2b62ff6ca878402fd8e21ca89865e0e3d18d94a` and `7a9b67384fdac00c4fe739b1fb7ad60f28f07e97`. Workflow #48806934299 (run 699) passed both required jobs, including native Rust 1.81 tests, strict Clippy, locked build and independent published-evidence verification. This supersedes the earlier “acceptance pending” wording in the original CIPC203 snapshot. The native source gate covers four authenticated component fixtures (3,072 complete assignment/reference checks, 12 ordinary boundary tables and 108 weighted tables); it does not claim a native replay of all 1,179 components.

## 6. Consolidated status and next review

Established within declared domains:
- Brown ((S,delta_A,delta_B)) readout is injective and reconstructs the third component exactly.
- On the zero-sum slice, any two components determine the third.
- Four registered line channels reconstruct the finite cube; ordinary axial projections alone have a ghost ambiguity.
- Diagonal color-equivariant rules are exactly represented by nine normalized cells and are closed under composition.
- CIPC203's tested color execution reproduces the original local truth and weighted boundary tables.

Not established:
- That every finite-universe state is constrained to (S=0).
- That diagonal color equivariance alone preserves arbitrary signed magnitudes, weights, support, or independent phase references.
- That color-table execution is faster; the recorded implementation is slower.
- That local recovery or finite fixture results establish a polynomial worst-case SAT bound or unrestricted P=NP.

## 7. Domain check before applying the nine-cell reduction to SAT factors

The nine-cell representation applies to a rule with exactly three arguments satisfying the common-shift identity. It cannot simply be applied to an arbitrary eight-input CNF factor: that factor has a different input domain, and CIPC203 does not establish invariance under independent shifts of its eight inputs. The reference color and the TRUE/FALSE neutral elements are part of the gate semantics. Shifting the reference is a change of registration; it is not, by itself, a quotient of the eight-input assignment space. Do not claim a 3-fold reduction of the 3^8 partial-state table without a separate proof for the complete composed circuit and its constants.

The safe reuse target is therefore gate-level: preserve each gate's three-input ColorRule identity, retain the exact support and registration of its operands, and intern repeated subexpressions only when their ordered supports and phase references match (or when an explicitly proved transport maps them). A composed node whose support grows beyond three inputs must remain a registered expression/DAG node or use a separately proved k-input normal form; it must not be mislabeled as a nine-cell rule.

## 8. Consolidated next review

Do not create another ABC demonstration. Compare a support-aware gate-level color-expression DAG against the existing registered Boolean DAG on the same source corpus. Count reuse only when it avoids actual construction or execution work. Preserve the full Brown residual, original variable registration, support, weights and phase reference. Compare cold construction, warm reuse, storage, peak memory and total work against the existing bitmask/DAG baseline. Keep the existing bitmask path as the control because the recorded explicit color-table path is slower. The full w48 contraction and general P=NP claim remain open.
