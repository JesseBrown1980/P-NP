# CIPC182 — Incremental forward/reverse conditional boundary PLAY

2026-12-11. Source archive SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. Original w48 factors authenticated and rederived via CIPC174 extractor. For each immutable inner-plan leaf, record a bitmask of exterior variables determining it. For each contraction output, take the union of its input masks. Between assignments a and b, recompute precisely those intermediate values whose masks intersect a XOR b (conservative dependency criterion). The others retain identical values by induction over the plan. This is dependency-aware incremental evaluation, not a new general complexity theorem or an inverse of variable summation.

Five original checkpoints, deterministic Gray-ordered sequences beginning at fixed address, respectively 81,27,27,3,3 distinct queries, then reverse without resetting. Three fresh-versus-incremental repetitions. All 277 forward/reverse values per repetition agree with fresh Generator PLAY; 15 additional selected queries agree with the separately ordered original-factor independent checker. Each checkpoint checks repeated input causes zero recalculation, and an all-bit change agrees with fresh PLAY. Total 5975239 fresh intermediate output cells per sweep vs5681167 incremental, 5198 vs4098 contraction executions. Retained intermediate values require additional memory; no peak-memory improvement is claimed.

| Step | Queries | Fresh cells | Incremental cells | Cached scalar slots | Fresh median ns | Incremental median ns |
|---:|---:|---:|---:|---:|---:|---:|
|16|161|33971|22363|419|38128234|22430653|
|20|53|97043|76211|2199|43011676|32394345|
|24|53|946315|836491|18415|225130075|196569664|
|28|5|1040635|969467|208903|293920651|230011695|
|30|5|3857275|3776635|772355|993787941|1015201010|

Measured elapsed excludes original extraction, common plan construction, cache setup (reported separately in raw results), verification and process startup. Fresh/cached alternating in the same Python process, integer NumPy object arrays, OPENBLAS_NUM_THREADS=1. Step30 caching is slower, with only 2.09% fewer output cells. Use dependency cost estimates and a memory budget rather than universally choosing caching. No matched production solver speedup or full w48 count. No new w48 independent slice coverage. Native checked-u128 candidate adds immutable plan-bound incremental state, invalidates cache on failure, tests Gray-order reverse and overflow reset. Source commit 7a180cd7699d6592230523b06333d9e051372a31; new native gate pending. FN046 full native and independent archive PASS run48781743503.

Replay ZIP CIPC182-incremental-boundary-replay.zip SHA256 97c4f21bb819157493c922370f28b9b588786455270c651a97e5c299eb2b0bd3; ZIP integrity PASS, scripts, exact counters, logs, member SHA manifest. Requires original source archive and NumPy. Next: cost-aware selection of exterior coordinates and cached messages; certified CRT and full independent w48 fan-in; atlas regeneration. The general P=NP, historical Pi and continuum Yang–Mills questions remain open.
