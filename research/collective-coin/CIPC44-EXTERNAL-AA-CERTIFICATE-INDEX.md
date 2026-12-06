# External proof certificate index — 2026-12-06
P=BQP remains unverified: Dec 4–5 public rumor denied by OpenAI researchers. No public P=BQP proof located. Do not classify as accepted.
## Aaronson–Ambainis
David Turturean, arXiv:2611.09773v1 (2026-11-06), https://arxiv.org/abs/2611.09773. Source repository https://github.com/physical-superintelligence/aaronson-ambainis; release commit reported as 2a6ceaef872ae993708950f951989134084b851a.
- Statement https://github.com/physical-superintelligence/aaronson-ambainis/blob/main/AaronsonAmbainis/Conjecture.lean
- Theorems https://github.com/physical-superintelligence/aaronson-ambainis/blob/main/AaronsonAmbainis/Main.lean
- Verification https://github.com/physical-superintelligence/aaronson-ambainis/blob/main/notes/VERIFICATION.md
- Axiom audit https://github.com/physical-superintelligence/aaronson-ambainis/blob/main/notes/AXIOM_AUDIT.md
- Comparator records https://github.com/physical-superintelligence/aaronson-ambainis/tree/main/verification/comparator
- Manifest https://github.com/physical-superintelligence/aaronson-ambainis/blob/main/SHA256SUMS
Publisher-reported source digest (87 input files, not archive hash): 593eda9c5d897c139e9b797820498b001a6151d2e1d6e19371f6d2bb5b5261bd. Lean 4.33.0, Mathlib v4.33.0. 119 named results depend only on propext, Classical.choice, Quot.sound. Publisher records Lean and lean4lean replays; historical comparator has privilege caveat and unsandboxed runs explicitly not certificates. No independent local replay performed here.
Statement: Boolean cube bounded low-degree polynomial with variance >= epsilon has some coordinate squared flip influence >= (epsilon/d)^7. Consequence is average-case classical query simulation, not worst-case polynomial total runtime or P=BQP. 
## Follow-up papers
- Huffstutler, Miloschewsky, Podder, 2026-11-09: https://arxiv.org/abs/2611.12795 (short self-contained argument; O(Q(f)^6/(epsilon delta)^2) deterministic queries on 1-epsilon fraction of domain of density delta).
- Blanc et al., exposition https://arxiv.org/abs/2611.11626.
- Cakan, Khurana, Tomer, 2026-12-03: https://arxiv.org/abs/2612.06198 (stronger query simulation with poly(q,1/epsilon,log(1/delta)); impossibility result restricted to quantum-accessible random-oracle model, not general cryptographic break or P=BQP).
## CIPC44 proposed target
Exact integer influence numerators on Boolean test fixtures first; compare influence-based conditioning versus min-fill and fixed order, then separately test ternary analog with pairwise resampling under uniform trits. No import of Boolean theorem to GF3 without proof. Charge influence estimation, representation access, approximation errors, query count and total time separately. Existing CIPC43 certificates unchanged. External links indexed, not a vendored or independently reproduced proof package.