# OpenGoat / P-NP cross-certificate atlas — 2026-12-13

**Status:** SOURCE_REVIEWED; upstream reports its theorem files machine checked. Local Lean replay has not been performed. No imported theorem is automatically a certificate of the Rust implementation. No new P=NP result. This is a source-pinned comparison, not a ranking or comprehensive review of the hive.

[Machine-readable registry](OPENGOAT-CROSS-CERTIFICATES.json) · [External complexity ledger](../EXTERNAL_COMPLEXITY_20261130.md)

## Source anchors and verification boundaries

- OpenGoat snapshot: [`4db4bf951404b36631eab8311508cfb712268273`](https://github.com/open-goat/pequalnp-proofs/tree/4db4bf951404b36631eab8311508cfb712268273); [checker policy](https://github.com/open-goat/pequalnp-proofs/blob/4db4bf951404b36631eab8311508cfb712268273/README.md), Lean v4.36.0 and Mathlib `fc4f59e577feb1a4956671bc04ac18aaaf8cd842`. Apache-2.0. Links and original mathematical summaries only; no vendored Lean sources or Node tooling.
- P-NP accepted base: [258960f](https://github.com/JesseBrown1980/P-NP/commit/258960f191391610c57b775cbf21067834451044). CIPC203/209 ordinary count closed ([CRT](CIPC209-FULL-CRT.hbp)); separate weighted objective [#97](https://github.com/JesseBrown1980/P-NP/issues/97) OPEN. [CIPC229–232 gate](https://github.com/JesseBrown1980/P-NP/actions/runs/49150384963) PASS; 30 normalized coefficient bits plus 358 extracted bits for node 1; degree ceilings 53/69/85 at precision 32/48/64. CIPC233–236 integrated [native gate](https://github.com/JesseBrown1980/P-NP/actions/runs/49166634907) PASS and [merged](https://github.com/JesseBrown1980/P-NP/commit/d1df7309b884620afc9da6c0b037d3536786c466); both second-layer node-1 polynomials recovered. CIPC237–238 native candidates.
- Git commit/blob identifiers authenticate versions, not mathematical truth or independent SHA-256 acceptance. Upstream theorem statements, our transfer hypotheses, experimental observations, and accepted original-source computations are different evidence types.

## Cross-certificate map

| ID | External source (pinned) | P-NP certificates | Relationship | Scope and missing bridge |
|---|---|---|---|---|
| OG01 | [L_lib_491](https://github.com/open-goat/pequalnp-proofs/blob/4db4bf951404b36631eab8311508cfb712268273/lean/PEqualNP/Outside/L_lib_491.lean) | CIPC224, CIPC229, CIPC233, CIPC234 | SPECIAL_CASE | Unique Boolean multilinear representative over F2, with degree-preserving polynomial-calculus derivation. Prove weighted normal form and summation over dyadic quotient rings; no field-only proof transfer. |
| OG02 | [L079](https://github.com/open-goat/pequalnp-proofs/blob/4db4bf951404b36631eab8311508cfb712268273/lean/PEqualNP/Library/L079.lean) | CIPC203, CIPC229, CIPC230 | RELATED | Existence of multiquadratic oracle extension by multilinear extension. Authenticate local tables and prove contracted polynomial degree ceiling; existence does not establish cheap construction. |
| OG03 | [L063](https://github.com/open-goat/pequalnp-proofs/blob/4db4bf951404b36631eab8311508cfb712268273/lean/PEqualNP/Library/L063.lean) | CIPC213, CIPC227, CIPC230, CIPC235, CIPC236 | LIMITATION | Query evasion over fields: at least 2^n-|Y| cube points have a degree-at-most-two-per-variable indicator extension vanishing on Y. Separate unrestricted multivariate sampling from bounded-degree univariate interpolation; certify sufficient unit-separated points. |
| OG04 | [L_lib_3121](https://github.com/open-goat/pequalnp-proofs/blob/4db4bf951404b36631eab8311508cfb712268273/lean/PEqualNP/Outside/L_lib_3121.lean) | CIPC217, CIPC226, CIPC231 | ANALOGY | Exact rank formula for a particular alternating path matrix over a field. Construct an explicit matching matrix isomorphism, prove row/column independence, account for rank over fields versus modules over Z/2^p. |
| OG05 | [L037](https://github.com/open-goat/pequalnp-proofs/blob/4db4bf951404b36631eab8311508cfb712268273/lean/PEqualNP/Library/L037.lean) | CIPC203, CIPC204 | LIMITATION | Dense indexed witness output length obstruction for binary-encoded variable identifiers. Charge sparse registration, inverse map, witness retrieval, expansion, and verification separately; not a SAT-decision lower bound. |
| OG06 | [L111](https://github.com/open-goat/pequalnp-proofs/blob/4db4bf951404b36631eab8311508cfb712268273/lean/PEqualNP/Library/L111.lean) | CIPC203, CIPC205 | CONDITIONAL | RUP run containing empty clause converts to resolution refutation of length at most 4r(n+1). Implement a sound RUP certificate producer/checker for UNSAT instances; do not infer short proofs or fast search. |
| OG07 | [Defs.Base](https://github.com/open-goat/pequalnp-proofs/blob/4db4bf951404b36631eab8311508cfb712268273/lean/PEqualNP/Defs/Base.lean) | EXT01-07, CIPC206, CIPC208, CIPC209 | DEFINITIONS | Encoded Turing-machine time, polynomial-time decidability, P, NP and reductions. Specify encoding, uniformity, preprocessing, storage, bit complexity and input-length-dependent bounds; finite completeness not P=NP. |
| OG08 | [Defs.SyntacticMultilinear](https://github.com/open-goat/pequalnp-proofs/blob/4db4bf951404b36631eab8311508cfb712268273/lean/PEqualNP/Defs/SyntacticMultilinear.lean) | CIPC224, CIPC225, CIPC226, CIPC234 | DEFINITIONS | Circuit wire support and syntactically multilinear disjoint AND operands. Track overlapping supports explicitly; weighted quotient can combine overlaps, so it is not necessarily a syntactically multilinear circuit. |

## OG01 → CIPC234: weighted Boolean quotient bridge

**Mathematical derivation, not yet a Lean proof or native source acceptance.** Let R be a commutative ring, U a finite variable set and S a selected subset. Put w_i = 2 for i in S and w_i = 1 otherwise. The quotient by y_i^2 - w_i y_i is a free R-module with squarefree monomial basis e_A, A subset U: successive division by the monic quadratics gives the unique normal form, including over rings with zero divisors. Multiplication is

    e_A e_C = 2^|A ∩ C ∩ S| e_(A ∪ C).

This is associative because for each selected coordinate, the total power of 2 in a product of k monomials is max(0, number of occurrences - 1), independent of parenthesization. Nonselected coordinates follow the ordinary Boolean quotient. This extends ordinary squarefree normalization but does not follow directly from L_lib_491, which is formulated over F2 with ordinary Boolean relations and a polynomial-calculus degree bound.

Define a linear functional L_S(e_A) = 2^|(U \ S) \ A|. On selected axes its values on 1 and y are both 1; on unselected axes the values on 1 and y are 2 and 1. This is an algebraically defined functional; do not divide by 2 inside a dyadic ring. Nor is equality on y=0,2 sufficient for unique normal form modulo 4 (2y vanishes at both).

For integral local polynomial factors f_j = sum_A c_(j,A) x_A, ignore zero coefficients and define

    m_j = min_A [v2(c_(j,A)) - |A ∩ S|]
    B = |S| + sum_j m_j
    g_j = sum_A (c_(j,A) / 2^(m_j + |A ∩ S|)) e_A.

Every displayed scaled coefficient is integral; negative exponents mean multiplication by a power of two. If a factor is identically zero the contraction is zero. For B >= 0,

    sum_(x in {0,1}^U) product_j f_j(x) = 2^B L_S(product_j g_j).

**Proof:** expand one monomial choice from each factor. Let A be their union. The weighted product contributes the power 2^(sum_j |A_j ∩ S| - |A ∩ S|), and L_S contributes 2^|(U \ S) \ A|. Combining the outer and local scaling factors gives exponent B - sum_j m_j - |A ∩ S| + |(U \ S) \ A| = |U \ A|, precisely the number of Boolean assignments extending that monomial. Add over all choices. The same identity applies coefficientwise when the coefficients are polynomials in a deformation variable. If B >= p, the original contraction vanishes mod 2^p. Otherwise calculate the weighted quotient product modulo 2^(p-B) and restore 2^B. Select S=empty as a nonnegative baseline. Finite-precision source coefficients must be handled consistently: exact local division is on integer representatives; the original contraction mod 2^p is unchanged by replacing source coefficients by their residues mod 2^p. Do not claim arbitrary precision lifting from low-bit residues.

### Independent integer audit performed this round

Three Boolean variables; 32 deterministic signed-coefficient networks of three pair factors; all eight choices of S; target precisions 1 through 8. Compare the ordinary eight-assignment sum to the weighted quotient identity and repeat products at residual modulus for nonnegative B. All exact comparisons passed (256), with 448 negative local scaling occurrences; 295 zero shortcuts and 1,449 reduced-precision comparisons passed. The exact-identity receipt is SHA-256 `fb2d0c5ea6b90d1c40da77724de2b9b74a5594476c5824bcd4f6af279841ec99`. This independent audit was executed in Python integer arithmetic, not the native production system; it does not certify CIPC234 source-scale execution.

Reproduction specification: for seed 0..31 and j=0..2, use supports m = 0, 2^j, 2^((j+1)%3), their bitwise union; coefficient = ((17*seed+13*j+7*m+3)%19-9)*2^((seed+j+m)%3). Omit zeros. For each S=0..7, calculate the exact ordinary sum Z, B and exact weighted sum V. Receipt line is decimal ASCII `seed|S|B|Z|V\n` in increasing seed and S order. For B<0 compare 2^(-B) Z = V as an integer identity; do not use negative outer exponent in native modular execution. For B>=0 compare exact identity and residual arithmetic at every p=1..8. No native PASS claim.

## OG03 → CIPC230/235/236: sampling completeness boundary

L063 explicitly constructs low individual-degree multivariate functions that agree with zero on an arbitrary queried set yet select individual cube points. Thus sample agreement alone cannot identify an unrestricted Boolean object. Our one-variable coefficient recovery is a different setting: prove degree <= d and obtain d+1 exact evaluations at distinct field points or ring points with pairwise unit differences. The Vandermonde determinant is a unit in the latter case. Extra points are verification controls, not substitutes for the degree certificate. A refusal at a required point is HOLD. A field-root sample does not imply polynomial divisibility or higher dyadic valuation without the proper source-layer certificate.

## OG05 and OG06: witness and refutation

L037's dense-index obstruction is encoding-specific: the one-clause example naming index 2^n has input length 2n+8 in their encoding and dense output length > 2^n. A sparse list of named variable/value pairs can bypass this output requirement; it does not bypass SAT decision complexity. Register the mapping and charge the complete decode and verification costs. L111 gives a resolution simulation conditional on a RUP run containing the empty clause, with factor 4 in its proved bound. It does not establish that such a short run always exists. Keep constructive SAT lifting, UNSAT refutation, exact counting and weighted contraction as separate acceptance obligations.

## Ordered transfer gates

| Gate | Required evidence | Current status |
|---|---|---|
| OG-G1 | Recheck pinned upstream statements, toolchain and theorem dependencies; independently replay Lean, audit axioms | source review complete; Lean replay OPEN |
| OG-G2 | Formalize weighted quotient basis/associativity and summation functional over arbitrary commutative rings | mathematical derivation and finite audit; formal proof OPEN |
| OG-G3 | Prove scaling and residual precision identity, map exact arithmetic operations to Rust and native replay | derivation + finite audit; CIPC234 native gate PASS |
| OG-G4 | Prove degree certificate and unit-separated interpolation contract, compare recovered coefficient layers | CIPC230 accepted; CIPC235/236 native gate PASS |
| OG-G5 | Explicit matrix model match and row/column independence proof; distinguish dyadic modules from field rank | [Integral split-rank derivation + finite audit PASS](OG-G5-PATH-SPLIT-RANK.md); source model match OPEN; CIPC238 source-specific dyadic diagonalization candidate |
| OG-G6 | Sparse witness address roundtrip and sound independent RUP refutation checks | existing SAT witness accepted; new generic obligations OPEN |
| OG-G7 | Uniform complexity audit including all resource terms, finite domain and budget separately declared | OPEN |

Maintain the existing Rust 1.81 integer-only, unsafe-forbidden, strict Clippy production gate. Do not add Node or V8 to the native engine. Separate upstream Lean rechecking from native acceptance. Neither project has established conventional P=NP by the certificates compared here.
