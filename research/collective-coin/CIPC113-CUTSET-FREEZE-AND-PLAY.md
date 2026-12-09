# CIPC113 — production cutset dependency caching
2026-12-09. Exploratory integer-only Python/NumPy object arithmetic. CIPC112 archive SHA256 54e49c51c9536c5e2fba9ccf2c93ba6f17527c193b5dcfbdcc5dd786a8e7dfb9 and original CIPC98 archive SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5 match receipts; CIPC112 inner SHA256SUMS checked. Prior certified boundary tables used unchanged. No native Rust 1.81 or external review.

Build bucket elimination tree with each leaf dependency equal to its original scope intersect cutset. At each elimination node union child dependency sets; a key is cut assignment restricted to this structural upper bound. Induction proves safe exact reuse. Not proof that every listed variable is essential. If output size s_i=2^w_i and dependency count d_i, ideal full memoization costs sum s_i*2^d_i output cells instead of sum s_i*2^k. Width22: 143395381248 naive ->142626660352 ideal (0.536% reduction); width18: 144388784128 ->142630600704 (1.218%). Ideal assumes unlimited context caching; largest nodes depend on all cut bits. No full contraction execution.

Hosted original slice zero, 16 width18 sub-slices, exact aggregate decimal SHA256 cc2fa4fa97fedef2993e4ebdfefec3a9b75ab66fc5c3613f8b594238d2278728. Single-slot per-node cache with global retained cell cap (not byte bound):
| cap cells | output cells computed | source leaf builds | first-run elapsed ns |
|---:|---:|---:|---:|
|0|17625584|9152|5213873882|
|4096|17621488|1968|4774036273|
|65536|17526928|943|4402460205|
|2000000|17526928|943|4427368710|
All counts agree with previous independent CRT. Gray traversal order weighted by each bit's sum of affected output sizes; sort ascending to place cheapest bit in most frequently flipped position. Optimal within reflected Gray bit permutations under full single-slot structural invalidation model; all 24 permutations tested for four varied bits. Optimized replay computes 17520688 cells. Repeat uncached/original Gray/weighted Gray times 4627229159/4620133454/4495747560 ns; timing gain not stable. No matched peak RSS measurement; cell cap not RAM cap.

Second original width22 slice index 1 (cut coordinate 45=1; other original cut bits zero): all 16 new width18 subslices evaluated with weighted Gray and 65536-cell cache in 4727425639 ns. Independent raw-table modular contraction and CRT on every sub-slice, 575 residues, 22054686218 ns four-worker wall time. Product of trial-division-verified primes exceeds each rigorous normalized count bound. Aggregate decimal SHA256 380e3910c43cc504a9dd31e26e2ba9a559af37542d831d6fb84cdae8fcc4f638. Separate verifier checks full structural census, 16 CRT receipt bounds and congruences, altered count refused. 84 random small models including zeros and isolated variables match brute force in every context at four cache caps. Total original width22 coverage 2/8192, 8190 outstanding. Not complete w48.

Archive CIPC113-cutset-freeze-and-play.zip SHA256 2176358e175a8be371b269fca12547522486d74699ec15f76130e480d2ffda9b contains executable code, parent archive, frozen inputs, census, schedule, count receipts and separate verification scripts. Archive supplied in conversation, not committed here.

Next: normalize context-specific unary products; investigate batched modular CRT and bounded memory arithmetic under matched end-to-end measurement. Preserve the negative result on dependency cache arithmetic savings. No full count, absolute floor or P=NP claim. Main unchanged.
