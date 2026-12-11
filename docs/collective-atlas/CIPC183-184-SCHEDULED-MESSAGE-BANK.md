# CIPC183–184 — Dependency-cost scheduling and bounded message inheritance

2026-12-11. Original w48 production archive SHA-256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. Original w48 CNF hash and source-rederived local tables checked. Separate arbitrary-precision Python integer / NumPy object diagnostic. Resume merged CIPC182 main fcdf763a80fbd40cbfcf47fea360e10bf8934572; no Bitcoin inputs.

CIPC183: cost of switching from assignment a to b is sum of 2^output-width for plan steps whose dependency masks intersect a XOR b. This is the exact number of output cells recomputed by FN047's conservative invalidation, not a complete arithmetic/runtime cost. Keep the identical unique query set and first assignment, compute pair cost matrix, nearest-neighbor path with deterministic tie-breaking, retain original order if cheaper, up to nine improving segment reversals. Retrace resulting path. No claim of globally optimal scheduling. Predicted cell counts including cold query match actual counters at all five checkpoints.

CIPC184: cache successful intermediate contraction messages keyed by immutable plan step and the projection of the boundary assignment onto that step's dependency mask. By induction, equal projected assignments yield equal messages. Never cache the final scalar outputs. Compare LRU to planned admission for the known query sequence: count occurrences of each projected key; consider repeated keys only; order by descending frequency, ascending size, step ID, projected key; reserve at most262144 scalar slots. No eviction in planned policy. Not a global cache optimum. Values are evaluated on demand, not precomputed. Unseen query keys are computed normally. Cached slot cap excludes live temporary arrays, map overhead and plan metadata. No total memory-reduction claim.

| Step | Queries incl reverse | Fresh cells | Gray incremental cells | Scheduled cells | LRU bank cells | Planned bank cells | Planned hits | Planned slots |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
|16|161|33971|22363|15739|6471|6471|1842|6272|
|20|53|97043|76211|69763|32703|32703|679|31596|
|24|53|946315|836491|828363|582537|555519|726|262092|
|28|5|1040635|969467|969467|969467|752639|58|235900|
|30|5|3857275|3776635|3776635|3857275|3584767|55|215548|
|Total|277|5975239|5681167|5659967|5448453|4932099|3360|—|

All 277 observations agree with fresh exact values in each of four arms and all three repetitions: 3324 comparisons. 15 additionally independently ordered source-factor queries match. Zero-cap control yields correct result and retains zero messages. Exact result hashes and scheduled addresses in replay. Planned bank avoids749068 output cells (13.19%) versus existing Gray incremental evaluator and1043140 (17.46%) versus fresh cell count. LRU evicted552 messages across checkpoints; width18 had zero hits, planned admission yields55 hits and191868 fewer computed cells than Gray incremental. No claim of complete w48 contraction.

| Step | Gray median ns | Scheduled median ns | LRU median ns | Planned median ns | Order planning ns |
|---:|---:|---:|---:|---:|---:|
|16|23964292|18861026|16930739|16676022|12204632|
|20|34125154|31108272|17576013|18218514|1514329|
|24|203507242|206366715|150596786|146768338|1626830|
|28|221140704|216641282|217897721|185696369|326083|
|30|1029519334|997991118|986903523|1019453488|317560|

Timing includes cache construction, excludes shared original extraction and generator construction, correctness checks and order planning (reported separately). Same Python process, fixed method order, three repetitions, OPENBLAS_NUM_THREADS=1. No randomized timing order or per-arm RSS; common process peak251440KiB. Including scheduling cost makes step16 planned bank slower than Gray for this single sweep; step20,24,28 improve, step30 essentially unchanged. Warm scheduling benefit is conditional on reusing the query sequence. No native speed claim.

Native candidate: native/src/collective_conditional_boundary.rs adds bounded schedule (243 unique queries) and plan-bound projected message bank (485 sequence length,262144 scalar slots), checked u128, exclusion of final scalars, invalid-address/duplicate-query/budget tests and forward/reverse exact comparisons on a small generated fixture. It clones cached Rust vectors on PLAY, unlike Python's shared references; no performance equivalence implied. Native source commit 1e381740070b9123667441531c2b1001952079a8, acceptance pending. Replay archive CIPC183-184-message-bank-replay.zip SHA256 3013129dace9b10bacc94df4b59153a21230d60fab7d1d332549830a869317a3; nine SHA-verified members plus manifest; ZIP CRC PASS. Requires original production ZIP separately. No Python executable added to repo. Previous FN047 full native acceptance run48782654678 PASS. Full independent w48 fan-in remains 35/8192 bases, no new slice coverage. General P=NP, continuum Yang–Mills and historical Pi remain open. Next: adaptive admission using measured costs, recursive cutset planning and bounded certified CRT, independent full-slice replay; regenerate atlas.
