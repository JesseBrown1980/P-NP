# CIPC102 — formula intake and exact intermediate content extraction
Date: 2026-12-09. Sources: pinned revision cf33598912f22fb27710f3dc09dba2623aa1c0af of https://github.com/riccardobrasca/statements_12_07. Original Lean conjectural statements remain candidate research material.

## Additional source locations
All 41 statements: https://github.com/riccardobrasca/statements_12_07/tree/cf33598912f22fb27710f3dc09dba2623aa1c0af/Statements
All five comparisons: https://github.com/riccardobrasca/statements_12_07/tree/cf33598912f22fb27710f3dc09dba2623aa1c0af/Comparison
Archive: https://github.com/riccardobrasca/statements_12_07/archive/cf33598912f22fb27710f3dc09dba2623aa1c0af.zip

## Formula extraction
SkolemPositivity.lean blob 1dbfa108480528c5ecb71f020a25ede9ccff567e: residue-class form u(Lm+r)=sum_i Q_i(m) beta_i^m; dominant modulus rho=max_i |beta_i|; dominant part Re sum_{|beta_i|=rho} Q_i(x) beta_i^m; dominant degree max degree(Q_i) over dominant indices; dominant count sum(degree(Q_i)+1) over dominant indices. Candidate for wave classification, not a reduction of generic SAT contraction.

ErdosSzemeredi.lean blob 25ba10d9d34933d81651cd199e8d5b707bf5ee60: h-fold sum/product sets; proposed bound |A|^(h-1/(n+1)) <= C*max(|hA|,|A^(h)|), C=tower(9,10^9*h^4*(n+1)^2+d+1), for number fields of degree <=d, h>=2, nonempty finite A. Treat as a candidate for measuring representation growth, not a proved algorithmic bound.

EffectiveRidout.lean blob b7771bec932ea386c8b5b444d97ee33e69981f8e: p-adic norms and coefficient L1 norm in rational approximation. For x nonzero, y>0, coprime, normalized error |alpha-x/y| times product_{p in S}|x|_p|y|_p. Proposed lower bound y^(-2-epsilon) under explicit large-height hypotheses. The ordinary identity |x|_p=p^(-v_p(x)) is useful independently of the conjectural estimate.

EffectiveRoth.lean blob 6a74f03fb05e67266af91433467efafddc243e2d: threshold T(e,n)=2^(2^64*(n+1)^6*(floor(log2(e*(n+1)))+2)^5), proposed separation y^(-2-1/(n+1)) < |alpha-x/y| above T times coefficient-height term, for an irreducible integer polynomial of degree >=2 and a real root. Not a general approximation oracle.

FourTermEquation.lean blob 7d13d6c32d8ab602a7ed85b3c01b02b305223baa: sum_{i=0}^3 c_i*x_i^N=0, N>=7, N!=8, c_i!=0, no pairwise cancelling terms; proposed height bound involving coefficient height, exceptional finite valuations, field discriminant, and Ackermann constants. Candidate cancellation diagnostics; hypotheses must not be omitted.

PolynomialValues.lean blob c1af8f2439774d391ed4b2f763dfbec5a89db317: proposed O(N/sqrt(log N)) distinct bounded integer-input values of a bounded-below rational binary polynomial, and degree-two restrictions on polynomial bijections of sectors with lattice points to N. FueterPolyaExplicit.lean blob 96b2a1b36c424131716ec4b043b78e5b6735cccc: proposed injectivity of x^n+3*y^n on Q^2 for odd n>=tower(6,421). Do not treat injective addressing as compression or efficient inversion.

## Exact adaptation
For a nonnegative integer factor table T, g=gcd of all entries. If g>1, replace T by T/g and multiply a global scalar by g. For g=0, retain the zero table (no division). Apply to original factors and after every exact bucket contraction. This is elementary content extraction, not a new theorem and not the same as CIPC88's weighted decision-diagram implementation. The counting invariant follows from distributivity. Same elimination order, same entries, same count. No treewidth or exponent reduction is claimed.

## Local test — CIPC94 certified orders
Input artifact SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5 (run 48185277801, frontier-root). Independently extracted original CNF factors using CIPC101 local extraction. Verified exact CNF and graph hashes. Used CIPC94 exact-width orders and checked entry work against accepted widths. Both arms use the same arbitrary-precision Python/NumPy object-integer elimination, no floats in kernels. 84 random small controls including zeros verified both arms by full enumeration. All three w28 counts exact in both arms.

| Case | Entries both arms | Retained bits baseline | Retained bits normalized | Reduction | Max retained entry bits before/after | Baseline/normalized ns |
|---|---:|---:|---:|---:|---|---|
| bank_r0 | 1896959 | 260085798 | 169322881 | 34.90% | 415/259 | 1319806688/1404520862 |
| unseen_r1 | 1269247 | 148766406 | 96813118 | 34.92% | 335/190 | 614709357/729372857 |
| unseen_r2 | 877567 | 95711534 | 63425892 | 33.73% | 325/187 | 469363989/531507556 |

Retained bits = sum of bit lengths of non-scalar intermediate output entries at creation, not actual peak RAM or serialized archive size. Single matched timing per arm includes bit-length instrumentation and GCD cost. Normalized arm slower 6.4%, 18.7%, 13.2%. No speedup claimed. GCD calls 1890514/1269709/874592; content extractions 23/43/48. A future candidate is source-derived guaranteed local divisor extraction without exhaustive output GCD scans, comparing actual native runtime and memory at the same certified elimination work. The original CIPC101 cap12 46-to-26 prime result is not a completed full CRT verification. Neither result changes the counting exponent.

Local normalization.py SHA256 e55f3513d8b8ed3c5a20a2b1f0507bcefa7f55e1d92b079d292c89e0d8129464. Local NORMALIZATION-RESULTS.json SHA256 b30cfcef36bc27ca3191da11be0cd1111cd7d1cc096150255f5361bfec4f0dcc. Local exploratory test only; no hosted run or independent replay, no new executable source registration. Software acceptance remains pending. No P=NP claim.
