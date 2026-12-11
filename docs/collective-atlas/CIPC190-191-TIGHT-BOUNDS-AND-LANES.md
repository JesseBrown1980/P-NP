# CIPC190–191 — Tighter certified CRT bounds and shared-topology modular batches

Original production ZIP SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5; original CNF and local factors reauthenticated by prior extractor. Python/NumPy integer diagnostic separate from native Rust. Same three original w48 conditional addresses as CIPC188–189; no new full w48 slice coverage.

## FN053 — Bounded mini-bucket sum/max upper bound

Restrict each original nonnegative pair factor at the exterior assignment and extract its integer gcd content g_i. Let G be their product. Group the factors incident to eliminated variable v into mini-buckets, each union scope at most cap+1. If h_j is the product of factors in group j, pointwise sum_v product_j h_j <= (sum_v h_0) product_(j>0) max_v h_j. All other factors are nonnegative; induction preserves an upper bound on the normalized sum. A single group is exact. Free interior vertices multiply the bound by two. This is established mini-bucket inference, not a new general mathematical inequality. Test caps4,6,8,10,12 with min-fill and min-degree order; choose the smallest certified bound without consulting expected values. All three choose cap12.

| Checkpoint | Prior bound bits | New bound bits | Prior lanes | New lanes | Bound output cells | All 10 bound trials ns |
|---:|---:|---:|---:|---:|---:|---:|
|30|1041|773|33|25|76685|282950064|
|32|1087|807|34|26|98175|265815357|
|34|1131|844|36|27|124273|295333292|

Freshly calculate all 78 reconstruction residues from original source using cutset width16; select an additional prime per query for separately ordered original-factor witness. Reconstruct under new bound and restore G. All three exact integers match prior 841-,868-,898-bit values. 84/84 one-lane mutations, changed witness and insufficient-product controls rejected. Lane count decreases 25/103=24.27%, excludes witness lanes equally. Lane elapsed ns 728799273,2268164559,9194893982; witness ns150360727,530926801,2251306076. Bound construction costs explicitly reported, not a measured end-to-end acceleration over previous runs. Native checked 2048-bit SourceBound kernel in collective_wide_crt.rs, supplied interior order, cap12, 1 million output cells and16 million factor reads; conservative overflow refusal. Tests on small source pairs, exact no-split case, wide scalar and malformed input controls. Source commit ab7d89cb9d61f03bf3400f3e33386c8e34c6bd54; native acceptance pending.

## FN054 candidate — Shared-topology batched modular lane execution

Use the same contraction topology and boundary registration for a trailing lane dimension. Independent modulus per lane, no sharing numeric residues between primes; reduce after every multiplication and binary sum. uint64 safe because p<2^32 and two residues sum<2^33. Eight identical prime lanes per checkpoint, batch sizes1,2,4,8, two repetitions with reversed method order. All 192 residues agree with previously computed exact receipts (3 checkpoints x 4 methods x 2 repeats x 8 lanes). No final answer cache. Median of two measurements, in ns:

| Checkpoint | Separate lanes | Batch2 | Batch4 | Batch8 |
|---:|---:|---:|---:|---:|
|30|189766263|259161622.5|193855444|160917589|
|32|641780039|868303714|553144377|481312451|
|34|2711167644.5|2978987318|2144730711.5|1742389678.5|

Timing excludes shared generator setup, source extraction and correctness comparison; includes execution for same eight lanes. 8-lane median gains 1.18x,1.33x,1.56x, while batch2 slower in every case. Process peak KiB137468,131792,131020 respectively across all arms; not per-arm memory comparison. No universal SIMD acceleration or claim of cross-prime numerical answer reuse. FN054 Python diagnostic only; native batched lane implementation not submitted. No new full count or general complexity result.

Replay archive CIPC190-191-tight-bound-lane-replay.zip SHA256 6d563f334564ef4906fdc382afd4b2542e15d391a395e0854bd894215dcb2e4f; 22 member hashes and ZIP CRC PASS; requires original archive separately. Prior-art citation: Dechter and Rish, Mini-buckets: A general scheme for bounded inference (2003); source bound inequality given above. Next: independently verify wide native bound construction on original fixtures, charge all costs of full CRT recovery, choose cutsets/lane tiles jointly, extend w48 checkpoints and regenerate atlas. Full independent w48 fan-in remains 35/8192 bases, general P=NP open.
