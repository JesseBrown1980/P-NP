# OG-G5 — integral path factorization and split-rank bridge

2026-12-13. Mathematical derivation and independent integer audit; not locally checked in Lean, not native production acceptance, and not yet an isomorphism with the w48 source contraction.

Source: [OpenGoat L_lib_3121](https://github.com/open-goat/pequalnp-proofs/blob/4db4bf951404b36631eab8311508cfb712268273/lean/PEqualNP/Outside/L_lib_3121.lean), blob 055ee8d8a53ee8e3b69ca908ddf6958ab450f3ac. Its alternating-map communication matrix uses all maps between finite named state sets and all terminal Boolean readouts. This hypothesis is essential.

## Integral extension of the path factorization

Let w_j=d_j+1 be layer widths, j=0..k-1, k even. Admissible paths have an initial zero segment followed by strictly positive state names. The number is r=sum_(t=0)^k product_(j=t)^(k-1) d_j, including the empty product 1. The recurrence is r_(j+1)=1+d_j r_j with r_0=1.

For a transition map f, use local entries l_none(f)=1 and l_(u,v)(f)=[f(u)=v]-[u!=0][f(0)=v], for v>0. Transition to zero from a nonzero state is excluded. The initial mass is m_u(z)=[u=0 or u=z]; terminal entries are h(0) for u=0 and h(u)-h(0) otherwise. The source theorem factorizes M=UV^T with one column per admissible path, left and right path products over alternating maps.

Construct explicit integer coefficient-extraction functionals. Denote evaluation at the zero map by E_0 and at the map taking only input i to output v>0 by E_(i,v). Then:
* D_none = E_0.
* D_(u,v) = E_(u,v)-E_0 for u>0.
* D_(0,v) = sum_(i=0)^(a-1) E_(i,v)-a E_0, for input width a.

Direct substitution gives D_l(l_m)=delta_(l,m). Initial mass duals: E_0 for label zero and E_u-E_0 for u>0. Terminal duals: evaluation at the all-ones readout for zero and at the readout indicating only u for u>0. Each is an integer linear combination of evaluations. Tensor these duals over the appropriate transition blocks, endpoints included on the right. The admissible path label tuples are injective on each side: each alternating edge label records both endpoint names (or both zero), and right endpoint labels supply the remaining names. Consequently the tensor duals select exactly their designated path.

Let L be the left extraction matrix and R the transpose of the right extraction matrix. LU=I_r and V^T R=I_r. Therefore

    L M R = I_r

as an integer identity, hence over any commutative ring after base change. For any nonzero commutative ring with identity, the minimum inner dimension of a matrix factorization of M is exactly r: the explicit factorization gives the upper bound; reducing a hypothetical smaller factorization of I_r through any maximal ideal gives a contradiction to field rank. This is a split factorization, not a claim that arbitrary dyadic matrices have a field-style rank or that modular ranks determine integral rank. In particular, over Z/4 the matrix [2] is nonzero but has zero reduction modulo two and no unit inverse. Unit split extraction is stronger than sampled rank agreement.

## Independent audit

[Historical reproduction script, research branch only](https://github.com/JesseBrown1980/P-NP/blob/2164d8032b0497f13e1abc761ba0621a34357b85/docs/collective-atlas/OG-G5-RANK-AUDIT.py): executed in Python exact integer arithmetic, no external dependencies. Tested 30 width configurations (9 two-layer, 16 four-layer binary-width, four mixed-width, one six-layer). For each, independently simulate the original map composition for every matrix cell, compare to path factorization, evaluate both integer dual systems and the full LMR identity, and perform modular elimination over primes 2, 3, 5, 11, 65521.

| Check | Passed |
|---|---:|
| Configurations | 30 |
| Direct matrix entries vs factorization | 58,498 |
| Left and right dual entries | 1,636 |
| Entries of LMR vs identity | 818 |
| Modular rank comparisons | 150 |

Canonical JSON-lines receipt SHA-256: 7e7992a5f138e47d0306f16e5d821e8bfaa50be29605895749adb736437f355b. Largest tested cell counts 15,552; example widths (2,2,3,3) yield a 108 x 144 matrix with exact inner dimension 15. Widths (2,2,2,2,2,2) yield 64 x 128 with inner dimension 7. The counts describe matrix dimensions and exact factorization, not measured whole-process memory or runtime savings.

## Transfer to Brown sphere and native contractions

The valid transferable primitive is a certificate consisting of M, U, V, L, R with M=UV^T, LU=I, V^T R=I. A compact message using the path coordinates can be decoded losslessly, and the left/right extraction identities prove that no smaller inner dimension suffices for this complete matrix. A restricted subset of transition maps can lose this independence: verify extraction again after restricting the source domain, and never infer exact rank from the full model. A general pair-factor network may not have the alternating full-map structure at all.

Next source task: define a concrete boundary matrix from authenticated CIPC203 local tables or CIPC217 packet clusters; construct a candidate factorization and independently verify it for every boundary row. Only if integer duals or unit minors are certified may we claim the corresponding split dimension over dyadic rings. If only a decomposition is known, report an upper bound; if only an odd minor is known, report a lower bound. Charge the cost of deriving, storing and applying U,V,L,R and source recognition. No w48 rank reduction, ETH refutation, or general P=NP follows from the present result.

## Native and formal gates

The audit ran outside production; no Rust compiler is available in the local execution environment. Port these tests to Rust 1.81 integer-only with strict Clippy, and separately formalize the integer duals and tensor construction in Lean. Keep the OpenGoat source pin, and preserve its field theorem as distinct from this proposed integral extension. The external theorem was inspected, not independently replayed in Lean.

## December 14 source-specific continuation

CIPC238 registers an authenticated source-boundary test on all 572 original pair matrices and 48 four-variable subnetworks with all three balanced flattenings, at precisions 4/8/16/32. Uses elementary invertible row/column operations over Z/2^p to check L A R = D and the inverse reconstruction; unit pivots and nonzero nonunit pivots are counted separately. It does not assume the source matches the alternating-map theorem. Native gate pending.
