# CIPC-ABC-01 — Prime-Power Surplus Representation

**Status:** exact identity established; ABC uniform bound OPEN.  
**Date:** 2026-12-11  
**Purpose:** define an integer-only, certificate-checkable representation of the classical (a+b=c) ABC inequality.

## 1. Domain and notation

Let $a,b,c\in\mathbb{Z}_{>0}$ satisfy
\[
a+b=c,\qquad \gcd(a,b)=1.
\]
Then (a,b,c) are pairwise coprime. For a positive integer (n), define
\[
\operatorname{rad}(n)=\prod_{p\mid n}p,
\]
with the product over distinct prime divisors. Let $v_p(n)$ be the exponent of prime $p$ in $n$.

Define the prime-power surplus of the sum:
\[
S_c(a,b)=\prod_{p\mid c}p^{v_p(c)-1}.
\]
Equivalently, $S_c=c/\operatorname{rad}(c)$. This is an integer.

For a local addition/cancellation record, define
\[
\kappa_p(a,b)=v_p(a+b)-\min\{v_p(a),v_p(b)\}.
\]
Because \(\gcd(a,b)=1\), at most one of $v_p(a),v_p(b)$ is positive, so their minimum is zero. Thus \(\kappa_p(a,b)=v_p(c)\). A verifier may establish this exponent by checking
\[
c\equiv0\pmod{p^{e_p}},\qquad c\not\equiv0\pmod{p^{e_p+1}},
\]
where $e_p=\kappa_p(a,b)$.

## 2. Exact identity

Pairwise coprimality gives
\[
\operatorname{rad}(abc)=\operatorname{rad}(ab)\operatorname{rad}(c).
\]
Also $c=S_c(a,b)\operatorname{rad}(c)$. Therefore
\[
\boxed{
\frac{c}{\operatorname{rad}(abc)}
=
\frac{S_c(a,b)}{\operatorname{rad}(ab)}
}
\]
This is an elementary identity, not a new conjecture and not an ABC proof.

## 3. ABC in surplus form

The classical ABC conjecture says that for every real \(\epsilon>0\), there is a constant \(K_\epsilon>0\), independent of the coprime triple, such that
\[
c<K_\epsilon\operatorname{rad}(abc)^{1+\epsilon}.
\]
Using the exact identity, this is equivalently expressed as
\[
\boxed{
S_c(a,b)
<
K_\epsilon\operatorname{rad}(ab)\operatorname{rad}(abc)^\epsilon.
}
\]
The strict/non-strict choice can be absorbed into the constant; the conjectural content is the existence of one uniform constant for all primitive triples.

For a rational exponent \(\epsilon=r/s\), with positive integers $r,s$, an integer-only equivalent target is
\[
\boxed{
S_c(a,b)^s
<
M_{r,s}\operatorname{rad}(ab)^s\operatorname{rad}(abc)^r,
}
\]
for a suitable positive constant (M_{r,s}) independent of (a,b,c). If a weak inequality is preferred, enlarge the constant. No logarithms or floating-point operations are needed to check an individual instance.

## 4. Certificate schema

A proposed exact certificate for one triple should contain:

1. $a,b,c$, with checks $a+b=c$ and $\gcd(a,b)=1$.
2. The distinct prime support of (ab) and (c), with independently checkable primality/factorization evidence.
3. For every $p\mid c$, an exponent $e_p\ge1$ and the two modular checks proving $v_p(c)=e_p$.
4. Exact products for $\operatorname{rad}(ab)$, $\operatorname{rad}(c)$, $\operatorname{rad}(abc)$, and $S_c$.
5. An exact integer comparison for any selected rational exponent (r/s).

A finite set of such certificates verifies only those triples. It does not establish a uniform (M_{r,s}).

## 5. Connection to the existing CIPC work — scope discipline

The repository README records CIPC103–105 as older source-derived identities involving prime valuations, common-divisor certification, retained pointwise divisors, and fraction-free pivot residuals. Those are candidate reusable mechanisms for certificate construction and exact normalization. They do not, by themselves, prove a bound on (S_c).

CIPC104's branch/cancellation perspective motivates recording the extra divisibility of (a+b) prime by prime. The general-prime modular checks above are the required arithmetic interface; no claim is made here that the older binary/branch certificates already implement or prove all such checks.

CIPC195–197's prime-group, endpoint-radical and CRT work may be useful for exact support reconstruction and bounded modular verification. Their existing finite-source results must not be promoted into an infinite uniform ABC bound.

## 6. CIPC103–105 transfer audit

The historical source records were reopened at their pinned source commit and their exact hypotheses were compared with the ABC setup.

### CIPC103 — source-derived prime-valuation content

CIPC103 certifies lower bounds of the form
\[
v_p\!\left(\sum_{b\in\{0,1\}}\prod_i T_i(y,b)\right)
\geq
\min_{b\in\{0,1\}}\sum_i v_p(T_i(y,b)),
\]
with source tables providing certified lower bounds for the factor valuations. This is useful for proving common divisors of structured sums of products without scanning output-table GCDs. The historical record explicitly notes that source-only metadata can miss extra p-adic cancellation in sums.

For the elementary ABC sum (a+b), the direct valuation inequality gives only
\[
v_p(a+b)\geq\min(v_p(a),v_p(b))=0
\]
when (gcd(a,b)=1). This is valid but trivial. It does **not** certify the positive exponent (v_p(c)) when (p\mid c), and it gives no uniform upper bound on that exponent. Therefore CIPC103's source-lower-bound mechanism cannot simply be relabeled as an ABC surplus bound.

### CIPC104 — branch-local content and exact 2-adic refresh

CIPC104 separates pointwise branch-local divisors and then refreshes (v_2) exactly on bounded output scopes using the lowbit of nonzero entries. Its source record says this detects additional divisibility created by addition, including odd-plus-odd, and charges the scan and divisions. This is the closest direct precedent for the local cancellation part of the ABC certificate.

The transfer is limited: the recorded refresh is specifically (p=2), on bounded contraction outputs. It is not a proof of corresponding all-prime estimates and does not give a triple-independent bound on (S_c).

### CIPC105 — exact residual representation

CIPC105 establishes exact factor/residual decompositions and fraction-free identities for its tested matrices and weighted contractions. This can inform exact bookkeeping and reconstruction of factors, but its record explicitly warns that a storage floor does not imply an arithmetic-complexity floor. No estimate there bounds the product of excess prime powers in (a+b).

### Consequence for the ABC program

The source audit supports a disciplined split:

1. **Local instance verification:** for each (p\mid c), prove (p^{e_p}\mid c) and (p^{e_p+1}\nmid c). This certifies (e_p=v_p(c)) exactly.
2. **Surplus assembly:** multiply (p^{e_p-1}) over the distinct primes dividing (c).
3. **Global theorem:** prove a uniform bound for that product across every primitive triple. None of CIPC103–105 supplies this last step.

For (p\mid c=a+b), coprimality implies (p\nmid a b), and the local certificate says (a\equiv-b\pmod{p^{e_p}}) but (a\not\equiv-b\pmod{p^{e_p+1}}). This is a useful exact witness; by itself it is just a restatement of the valuation and has no global force.

## 7. Local p-adic cancellation lemma — proved

**Lemma.** Let \(a,b,c\in\mathbb Z_{>0}\), \(a+b=c\), and \(\gcd(a,b)=1\). For every prime \(p\):

1. \(\min(v_p(a),v_p(b))=0\).
2. If \(p\mid c\), then \(p\nmid ab\).
3. For every integer \(e\geq1\),
   \[
   v_p(c)=e
   \quad\Longleftrightarrow\quad
   a\equiv-b\pmod{p^e}
   \quad\text{and}\quad
   a\not\equiv-b\pmod{p^{e+1}}.
   \]

**Proof.** If \(p\) divided both \(a\) and \(b\), it would divide their gcd, contradicting primitivity. Thus at least one of \(a,b\) is a \(p\)-adic unit, proving item 1. If \(p\mid c=a+b\) and \(p\mid a\), then \(p\mid b=c-a\), again a contradiction; the symmetric case is identical, proving item 2. The equivalence in item 3 is the definition of the exact exponent of \(p\) dividing \(a+b\), expressed as two modular tests. For \(p=2\), item 2 implies that any even \(c\) is the sum of two odd inputs, so \(v_2(c)\geq1\). No stronger lower bound follows from coprimality alone. \(\square\)

**Interpretation.** The lemma supplies an exact local witness for every prime-power contribution to \(S_c\). It does not constrain how large \(e\) can be across different triples, nor how the contributions from different primes combine. It is therefore a local certificate theorem, not the missing global ABC estimate.

## 8. Research obligations (OPEN)

- CIPC103–105 source audit completed at the pinned historical commit; before reuse, formalize any transferred statement with its original hypotheses and an independent proof.
- **Implemented; native Rust 1.81 tests, zero-warning Clippy, and locked release build PASS in workflow run `48840467910`. The factorization-replay path and the ten-record published regression batch, exhaustive p-adic witness checks, and bounded arbitrary-precision comparisons passed exact-head acceptance in [PR #90](https://github.com/JesseBrown1980/P-NP/pull/90), workflow run [`48843425238`](https://github.com/JesseBrown1980/P-NP/actions/runs/48843425238), and PR #90 was squash-merged as `01fe9c7957104db41b06ba143dec58577901fa77`:** `native/src/abc_surplus.rs` verifies primitive triples in the `u64` input domain using dependency-free trial factorization, exact prime valuations, `u128` storage for `rad(ab)` and the surplus, and a three-limb `U192` for `rad(abc)` and the identity comparison. The new `verify_p_adic_witness` checks exact valuations for arbitrary prime bases using checked integer powers; fixtures cover p=2, 3 and 5 plus wrong-exponent, composite-base and nonprimitive negatives. Supplied factorization witnesses can now be checked independently by `verify_factorization` and consumed by `certify_from_factorizations`; deterministic seven-base Miller–Rabin validates primality throughout the `u64` range, with pseudoprime and near-limit semiprime controls. Certificates retain the verified factorizations of all three inputs, so `check_rational_bound` can replay those witnesses without repeating trial factorization. The original `certify` entry point remains a transparent trial-factorization reference path. Rational-exponent instance checks use bounded, dependency-free arbitrary-precision arithmetic (`BigNat`, capped at 1,024 64-bit limbs per intermediate), so exact power comparisons can exceed `u128`; resource-cap or exponent overflow returns `None`. `check_quality_exceeds` also checks the exact threshold \(q>1+r/s\) by comparing \(c^s\) with \(\operatorname{rad}(abc)^{s+r}\), without logarithms or floating point; it returns no verdict only when the configured limb cap or exponent arithmetic is exceeded. Its trial factorization is a transparent reference implementation, not a fast large-integer factorizer.
- Ten published high-quality regression triples from the Leiden list are included with exact factorization witnesses, radicals and surplus values. The test suite also rejects adversarial false factorizations and false valuation claims, and exhaustively replays every prime-power cancellation witness for 3,931 primitive pairs. The data are consistent with the Leiden ABC-triples records and MathAtlas's recomputation. Larger-than-u64 input records remain outside the current certificate domain.
- Derive a genuinely uniform estimate for (S_c(a,b)), or identify a precise obstruction. This is the central unresolved obligation.
- Keep all finite replay results, heuristic patterns and computational bounds explicitly separate from a proof for all coprime positive integers.

## 9. Acceptance labels

- **IDENTITY:** the surplus identity in §2 is proved.
- **INSTANCE-CERTIFIED:** individual finite triples in the verifier's `u64` domain are checked; tests include 3,931 primitive pairs with inputs `1..=80` and ten published high-quality triples with exact supplied factorization witnesses.
- **UNIFORM-BOUND:** not achieved; requires a proof valid for every primitive triple.
- **ABC:** remains OPEN.

The native verifier accepts `u64` inputs and uses trial division; this is exact but may be slow for large prime factors. Its `U192` identity arithmetic covers the full product width needed for `rad(abc)` and the identity comparison on valid `u64` triples. Bounded `BigNat` now extends rational-exponent and quality comparisons beyond `u128`, subject to its 1,024-limb resource cap. Larger triple inputs and scalable certified factorization remain future work. The central research question is whether the additional prime-power content generated by addition can be uniformly controlled by the distinct prime support of the inputs, with the permitted \(\operatorname{rad}(abc)^\epsilon\) tolerance.


## 10. External regression-data provenance

The ten published high-quality regression cases used in the native tests are sourced from established ABC-triple records:

- Bart de Smit's Leiden University ABC-triples page: https://pub.math.leidenuniv.nl/~smitbde/abc/ . It defines the radical and quality and maintains the curated high-quality and unbeaten lists.
- MathAtlas, “Quality and Hits”: https://mathatlas.app/abc-conjecture/quality-and-hits . It reports the 241-record table and reports the Reyssat record as \(2+3^{10}\cdot109=23^5\), with \(\operatorname{rad}(abc)=15042\), and the Benne de Weger case \(1+2\cdot3^7=5^4\cdot7\). It describes multiplying out the rows and independently checking the sum, coprimality, radical and quality.

These are regression inputs, not proof evidence for the uniform conjecture. The native verifier independently checks the supplied prime-power products, exact sums, coprimality, radical identity, selected finite rational-bound comparisons and rational quality thresholds.


## 11. Published regression batch — 10 independently replayed records

The native test suite now includes ten published high-quality triples: the two initial examples plus eight additional rows from Bart de Smit's list of 241 known triples with quality above 1.4. The selected records are the top six by quality and four more within the current `u64` input range (#8, #9, #10 and #12; #7 and #11 exceed the range). Their published prime-power forms are supplied as factorization witnesses to `certify_from_factorizations`; the verifier independently checks primality, exponents, exact products, the sum, coprimality, radical identity, and surplus.

| Record | Exact prime-power equation | rad(abc) | S_c |
|---|---|---:|---:|
| Reyssat (1987) | $2+3^{10}\cdot109=23^5$ | 15,042 | $23^4$ |
| de Weger (1985) | $11^2+3^2\cdot5^6\cdot7^3=2^{21}\cdot23$ | 53,130 | $2^{20}$ |
| Browkin–Brzeziński (1994) | $19\cdot1307+7\cdot29^2\cdot31^8=2^8\cdot3^{22}\cdot5^4$ | 4,688,222,070 | $2^7\cdot3^{21}\cdot5^3$ |
| Browkin–Brzeziński–Nitaj (1993) | $283+5^{11}\cdot13^2=2^8\cdot3^8\cdot17^3$ | 1,876,290 | $2^7\cdot3^7\cdot17^2$ |
| de Weger (1988) | $1+2\cdot3^7=5^4\cdot7$ | 210 | 125 |
| de Weger (1988) | $7^3+3^{10}=2^{11}\cdot29$ | 1,218 | $2^{10}$ |
| te Riele–Montgomery | $5^3+2^9\cdot3^{17}\cdot13^2=11^5\cdot17\cdot31^3\cdot137$ | 309,733,710 | $11^4\cdot31^2$ |
| Nitaj (1993) | $13\cdot19^6+2^{30}\cdot5=3^{13}\cdot11^2\cdot31$ | 2,526,810 | $3^{12}\cdot11$ |
| Nitaj (1993) | $3^{18}\cdot23\cdot2269+17^3\cdot29\cdot31^8=2^{10}\cdot5^2\cdot7^{15}$ | 167,490,523,410 | $2^9\cdot5\cdot7^{14}$ |
| Schulmeiss–Hegner | $2^7\cdot23^8+19^9\cdot857^2=3^{22}\cdot13\cdot47^2\cdot263$ | 361,085,848,422 | $3^{21}\cdot47$ |

For every row, the test checks the exact quality threshold $q>3/2$ by the integer comparison $c^2>\operatorname{rad}(abc)^3$. This is a finite regression check only. The rational ABC upper-bound checker is a different direction of inequality: these high-quality examples are expected to violate the unscaled $\epsilon=1/2$, $M=1$ instance, and do not contradict ABC because its constant is allowed to depend on $\epsilon$.

**Range note:** all ten selected records fit the current $u64$ input domain and their quality comparisons use the bounded arbitrary-precision checker. The 241-row source list includes larger entries that exceed this verifier's current $u64$ domain; they are not silently claimed as tested. Extending to those records still requires a wider input and certified-factorization interface; the current arbitrary-precision arithmetic widens only the exponent comparisons, not the `u64` triple inputs.

**Source:** Bart de Smit, [ABC triples — high-quality list](https://pub.math.leidenuniv.nl/~smitbde/abc/?set=2), last updated 2019-03-02; the same 241-record list and provenance are summarized by [MathAtlas, Quality and Hits](https://mathatlas.app/abc-conjecture/quality-and-hits). The repository tests use the exact prime-power forms printed in the Leiden table. No claim is made that the list is complete beyond its stated historical scope.
