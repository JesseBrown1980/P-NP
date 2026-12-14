# CIPC249 — external mathematical inheritance into the collective

Status: CANDIDATE. No external executable, dependency or theorem proof is imported. Original native Rust transfer tests in `native/src/cipc249_external_inheritance.rs`; Rust 1.81, integer only, no unsafe. Full original-source and external matched benchmarks are pending. CIPC247–248 accepted at d529ccc6fc5fa82af0b5af31249694a803b6ef00.

| ID | External source | Collective integration | Acceptance still required |
|---|---|---|---|
| EXT-GANAK | [Ganak](https://github.com/meelgroup/ganak), [2026 entry](https://github.com/meelgroup/mccomp-ganak-appmc-2026) (reported Ganak revision 628d7c5) | Exact rational literal-weighted CNF interface; unique selector extension of each pair-table row; component caching with full-key equality | Source-pinned export of all 572 tables, exact independent solver result, matched resource ledger |
| EXT-SHARP | [SharpSAT-TD](https://github.com/Laakeri/sharpsat-td) | Decomposition-guided branching and conditional cache; compare with current cutset and width-20 plan | Pin upstream revision and benchmark exact mode, include preprocessing |
| EXT-TENSOR | [TensorOrder](https://github.com/vardigroup/TensorOrder), [contraction paper](https://arxiv.org/abs/1908.04381) | Alternative contraction tree and rank cost; preserve integer modular semiring | Exact source replay under alternative plan; no floating-point result accepted |
| EXT-DPMC | [DPMC](https://arxiv.org/abs/2008.08748), [ADDMC](https://github.com/vardigroup/ADDMC) | Project-join planning, canonical ADD vs dense tensor selection, exact function reuse | Scope-safe elimination and identical weighted results; include representation conversion |
| EXT-CPOG | [CPOG](https://arxiv.org/abs/2501.12906), [count-catcher](https://arxiv.org/abs/2610.36196) | Independently check semantic equivalence, disjoint sum and independent product, not just evidence hash | Verified source-to-circuit proof; Lean checker separately, no claim of formal verification of Rust |
| EXT-OG | [Existing pinned OpenGoat atlas](OPENGOAT-CROSS-CERTIFICATES.md) | Reuse existing eight source records rather than duplicate; add certificate transfer only with explicit hypotheses | Local proof replay and source-specific isomorphism |
| EXT-OAI | [October 25 exact counting preprint](https://github.com/openai/math/tree/main/preprints/The-Exponential-Time-Hypothesis-is-False-October-25-2026) | Preserve existing sparse-parity/interpolation and quotient experiments; require matched work, not theoretical speedup by assertion | Full algorithm construction and bit-complexity comparison |

## Exact interface theorem

For each two-variable table T, introduce four fresh selectors s_ab with CNF equivalence s_ab iff (x=a and y=b), weight(s_ab)=T_ab and weight(not s_ab)=1. For every core assignment there is exactly one auxiliary extension; its product of literal weights equals the original factor product. Thus the weighted counts agree, including zero entries. For 572 two-variable tables the unoptimized export uses 2,288 fresh selectors and 6,864 equivalence clauses. These are conditional size estimates, not an observed source export; inspect scopes and table provenance first. Native test checks 4,096 local truth comparisons and 2,048 composed assignments with a shared variable. Independent external solver mode must be exact, not approximate.

## Branch-local CRT

For a disjoint exhaustive cutset, Q=sum_b Q_b, Q_b=D_b R_b. D_b is a certified divisor of every compatible product, and U_b bounds Q_b. Once M_b>floor(U_b/D_b), R_b is unique in its nonnegative range. Compute reduced local products directly or invert D_b only when coprime to p. Keep branch IDs and source hash; reject missing or duplicate branches. The candidate tests 256 small branch reconstructions, no source-wide savings claim.

CIPC246 first residue: Q mod 2147483647 = 508857695. CIPC247 divisor mod p = 616819110. Reduced residue = 1855857075; restore by multiplication mod p. No repeated global contraction is necessary. Current certified 81-prime schedule remains valid; 80 outstanding global residues. No new hosted weighted lanes launched by this change.

## Next executable acceptance

1. Export and authenticate all source scopes and tables, bind auxiliary IDs and weights to original table identities; run exact Ganak and another solver on identical semantics. Do not confuse fixed CIPC203 weights with historical checkpoint36.
2. Integrate source branch-local bounds, group by identical residual factor scopes/values, and report total modular lane requirements versus 81 global primes. Hash keys are lookup aids; compare complete keys.
3. Schedule actual source lanes after verifying costs; track branches, source and prime identity, arithmetic and restoration. Preserve existing raw codebook where graded cost is worse.
4. Compare whole-process time, peak RSS, certificate bytes, verification time, preprocessing, failures and HOLD on matched inputs and hardware. Formal Lean evidence is separate from native acceptance. No general P=NP or global performance superiority claim.

Upstream links are attribution and method references, not vendored code. Pin exact versions and verify licenses before any future import.

## CIPC250–251 executable extension (candidate)

CIPC250 retains the 15 cut variables symbolically in the existing mini-bucket extremum algorithm, eliminates the other 33 variables once per objective, then evaluates all 32,768 conditional bound functions. For each branch, take the smaller of the conditional and global upper bounds for the product, and the larger of each conditional and global prime valuation floor. The nine exact prime exponents and source-bound quotient exponent determine a sufficient prefix of the accepted 81-prime schedule. Logarithm floors and ceilings use integer arithmetic scaled by 256. A 512-branch control compares both extremum directions to direct enumeration, including exact elimination at unrestricted width. The branch ledger includes each divisor exponent, not merely its bit size. Its task census is a scheduling bound, not a measured speedup. The previous aggregate residue cannot supply per-branch residues without authenticated branch-level evidence.

CIPC251 now implements the actual export of the 572 authenticated normalized tables, not merely an interface-size estimate: 48 core plus 2,288 selector variables; 6,864 clauses; 4,672 literal weight records; 36,608 explicit local assignment checks. The local scale divisor is separately published in hex. The export targets nonprojected Model Counting Competition weighted DIMACS (`c t wmc`, `c p weight L W 0`); see [Ganak documentation](https://github.com/meelgroup/ganak/blob/master/README.md), exact rational mode `--mode 1`. Every positive and negative literal weight is explicit. The hosted workflow publishes the weighted CNF, factor-row mapping, complete branch ledger and SHA-256 receipts. Exact external solver execution and independent global count remain HOLD.

## CIPC252–253: semantic replay and deterministic external counting (candidate)

CIPC252 reparses the actual serialized weighted DIMACS independently, checks the declared formula type, all variables, each unique clause and every literal weight against the authenticated 572-table source, and rejects extra, duplicate, omitted or modified constraints. Clause order and literal order are not mathematical identity. Eight deliberate mutation controls and a reordered positive control precede the full 6,864-clause/4,672-weight comparison.

CIPC253 adds an isolated external reference job after native evidence publication and its independent integrity check. Ganak 2.10.1, release source commit [52dee44282b25a52a740639cab8c0f48c8acc5ca](https://github.com/meelgroup/ganak/commit/52dee44282b25a52a740639cab8c0f48c8acc5ca), runs in exact rational mode with probabilistic caching disabled (`--mode 1 --prob 0`). Release tag and provider-published asset SHA-256 must verify before execution; the binary and input hashes are recorded. The asset digest is discovered from the official release at runtime, not independently pinned in this commit. The external process has a 1,200-second budget and publishes raw output, process result, hardware and GNU time metrics. No external binary is linked into native Rust. A completed nonnegative integer output must match all eight known small-prime residues and the CIPC246 large-prime residue. Nine matches are a screening check, not a uniqueness certificate. Timeouts, missing exact output and setup failures must not be promoted. Complete independent native CRT reconstruction remains outstanding. The next external reference should use a different algorithm, not a second invocation of the same solver.
