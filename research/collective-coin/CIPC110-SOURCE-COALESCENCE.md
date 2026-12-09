# CIPC110 — authenticated source coalescence and interaction normalization
2026-12-09. Integer-only Python/NumPy object arithmetic. Exploratory evidence; native Rust 1.81 and external review pending. No change to main solver policy.

Recovered GitHub Actions artifact 16228962279 (run 48185277801), SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. Four original production CNF hashes verified against its manifest. CIPC109 archive SHA256SUMS checked; pointwise replay PASS on 524288 assignments. No execution of downloaded binary.

Source-derived boundary is primal-graph degree >7. Removing boundary leaves components of six local variables with two boundary variables each. Every clause assigned exactly once. Signed bitset rectangle coalescence produces each conditional factor, verified against direct conditional bitset counting. Exact arbitrary-precision min-fill contraction reproduces all three complete w28 reference integers. w48 local factors only, full contraction not attempted (width 36). Rank-one 2x2 positive tables split into integer unary factors using primitive column GCD; scalar content extracted, scopes combined, order replanned.

| case | blocks | max local states | edges removed | width before/after | estimated output entries before/after |
|---|---:|---:|---:|---|---|
| w28 bank |198|59|0|19/19|1896959/1896959|
| w28 unseen1 |204|92|40|18/17|1400319/341951|
| w28 unseen2 |205|59|16|18/18|877567/765439|
| w48 unseen2 |572|57|0|36/36|159273861119/159273861119|

All three w28 counts also agree after normalization. Unseen1 order differs from CIPC104 certified order; compare only against matched current baseline. Entry estimate is sum 2^output scope, not operation count. Single-run contraction times original 614/337/151 ms vs normalized 668/49/101 ms; excludes local setup/planning, not robust speed benchmark. Local signed coalescence slower than direct conditional bitsets on all four cases (fold/direct ms roughly 22/11,22/12,21/13,71/39). Preserve negative evidence.

Independent verifier with no producer imports enumerates 301824 local assignments, checks 4716 boundary table entries across 1179 blocks and full clause coverage, and compares exact rational constant/unary/edge signatures of raw and normalized products. Four corrupt certificates rejected. 84 randomized counting controls and 84 positive factor normalization controls PASS. w48 has 60 distinct ordered 2x2 tables and 18 distinct nonunit interaction ratios across 572 edges, not evidence of reduced width.

Scaling: nine generated CNFs, 36 partition trials, 25 completed counts match independent component-cached DPLL, 11 capped without a count. State cap 32768 for fewer than 28 variables and 4096 otherwise (post-update cap, one update may exceed). Matching family with k independent crossing clauses has exactly 2^k retained states when split pairs cross the cut; graph swap places pairs together and needs one state. Original community partitions at 16/20/24 variables peak 150/739/812 states; all trials at 28 and 32 community variables hit resource cap. No universal polynomial bound. Graph swap minimizes crossing clauses, not actual state count. No industrial solver comparison.

Archive CIPC110-source-coalescence.zip SHA256 78c5ff693346d1c18431c6794d4d7fe3d3e4b72b3acc05b11840f25918ede1fc contains source artifact, parent archive, executable Python, complete factor certificates, raw timing logs, results, negative controls, independent verifier and checksums. Archive supplied in conversation, not committed here.

Next: use exact interaction-ratio/prime-valuation signatures and bounded frontier coalescence on original w48 graph; compare to certified elimination and independent CRT. Preserve refusal on caps. Full w48 independent CRT remains outstanding. No absolute mathematical floor or P=NP claim.
