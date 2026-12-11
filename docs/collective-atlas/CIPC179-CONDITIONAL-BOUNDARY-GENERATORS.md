# CIPC179 — Conditional boundary generating functions

2026-12-11. Original production archive SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. Replay checks original CNF hashes and all w48 local factors against prior source tables. Exact integer Python/NumPy object diagnostic, separate from native Rust acceptance.

For a fixed exterior assignment x, each original factor crossing the boundary becomes a unary function on one interior vertex. Multiply parallel internal factors; group restricted unary factors per interior vertex. Compile an elimination plan on the induced interior graph alone. PLAY substitutes the selected exterior bits into those unary functions and executes the compiled inner contraction. Factor ownership is conserved at each original min-fill step: source-factor IDs remain disjoint and complete; eliminated-vertex sets are disjoint within each bucket. This is an exact identity by restriction and distributivity, not an approximation. Plans are constructed for all 48 original prefixes; only eight checkpoints were evaluated. The number of interior assignments avoided is not itself a speedup measurement.

| Step | Interior | External boundary | Inner induced width | Original coefficients retained | Sum of inner output cells per query | Explicit interior assignments | Verified queries |
|---:|---:|---:|---:|---:|---:|---:|---:|
|6|2|26|1|148|3|4|9|
|12|12|36|2|952|29|4096|9|
|16|16|32|5|1252|211|65536|9|
|17|17|31|6|1308|403|131072|9|
|20|20|28|9|1488|1831|1048576|9|
|24|24|24|12|1692|17855|16777216|9|
|28|28|20|16|1888|208127|268435456|3|
|30|30|18|18|1976|771455|1073741824|3|

60 selected exact values match independent replay with original unmerged pair factors, independently restricted source tables, min-degree order and reversed axis registration. Of those, 27 also match explicit separable term evaluation at steps6,12,16. Nine scalar-change controls at step16: doubling one original source factor doubles every tested result, distinct from the unmodified value. All query selection uses a deterministic odd-multiplier address sequence. Full diagnostic elapsed11706548003ns and peak RSS298764KiB including all independent checks and explicit expansion. No exhaustive verification of every external assignment after step16. Do not compare retained source coefficient slots to bytes without charging scope and plan metadata.

Matched step16 benchmark: 9 queries, three repetitions; median compiled PLAY2552972ns vs explicit 65536-term evaluation2199673309ns (861.61x in this particular comparison). Construction of generator1141507ns vs original explicit reference expansion4420666093ns, separately measured. Both execute exact integer arithmetic and all outputs agree. Does not compare against a tuned independent variable elimination baseline or imply a general asymptotic speedup. This method is ordinary conditioning and variable elimination with reusable compiled topology; no novelty claim for the underlying algebra. At step30 only three conditional boundary values verified; not 30 fully materialized or fully summed eliminations. Step48 plan remains width36 with 159273861119 output cells and was NOT executed. No full w48 count, new independent slice coverage, or P=NP/ETH proof.

Native candidate: native/src/collective_conditional_boundary.rs, checked u128, supplied interior order, width18 and 4194304 sum-of-output-cells cap. Native original width26 fixture reuses all37 original pair factors and 729 source-coordinate probes; chain and invalid-input/overflow tests. Native implementation does not yet support arbitrary-precision step30. New source commit 53b4f20d277ca5f1a97d54242f2d2a8a67ee4ff0; acceptance pending. Prior FN045 complete native gate and independent archive both PASS run48780215261. Replay ZIP CIPC179-conditional-boundary-replay.zip SHA256 702de15c760ac3335f6a740d926e25e7d4dc76ca95285d8d5a98cd4e2e6b97fe, source/scripts, raw logs, exact query results and checksum manifest; ZIP integrity and member checks PASS. Requires original archive separately. Next: incremental query changes, shared factor-message caching, adaptive cutset choice with all construction costs, CRT native path, full independent w48 coverage, regenerated atlas.
