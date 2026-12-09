# CIPC114 — context-specific normalization and batched modular arithmetic
2026-12-09. Exploratory integer-only Python/NumPy; Rust 1.81 unavailable, external audit pending. CIPC113 archive SHA256 2176358e175a8be371b269fca12547522486d74699ec15f76130e480d2ffda9b, CIPC98 SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5 verified. Parent checksum manifest and verify113.py passed; working raw tables and order match archived bytes.

Condition cutset, multiply same-scope factors before GCD extraction. Axis arm first splits exact row and column gcds from each 2x2 factor into unary functions, then combines scope products and extracts their GCDs. Constants carried exactly. Separate rational constant/unary/cross-ratio signature verifier proves equality for each positive pair-factor product. For normalized factors f, bound B=2^n product max(f); choose distinct certified primes with product > B. Batched NumPy uint64 modular lanes share traversal, residues independent. p<2^30 guarantees product<2^60 and two-term sum<2^31. Broadcast multiplication begins at first operand instead of full ones array; acceleration not solely batching.

Matched original slice 0, sub-slice 0:
| mode | lanes | factors | bound bits | primes | total local s |
|---|---:|---:|---:|---:|---:|
|previous raw per-factor gcd|scalar|572|1057|36|5.124|
|merge scopes|scalar|241|731|25|3.340|
|axis + merge|1|241|719|24|0.964|
|axis + merge|4|241|719|24|0.854|
|axis + merge|8|241|719|24|0.699|
All match prior exact count. Timings include restriction, normalization, evaluation, CRT, exclude prime generation and startup; one sequential trial, no statistical speed claim. Cumulative process peak RSS after each arm 115620/115640/115640/158124/216328 KiB, not isolated per-arm peaks. Four-lane policy chosen to bound memory relative to eight lanes.

New original width22 slice index 2, second cut bit set, 16 width18 sub-slices: parent arbitrary-precision evaluator 5.830722193 s, four-worker four-lane normalized CRT 4.415600758 s, 393 residues, bound bits range 709–730. All counts agree. Aggregate decimal ASCII SHA256 b140409e285efdab66495f5ea0f1c0f9a1e4757b1aba4453ad230cd64a1f9294. New max per-worker RSS high water 165168 KiB, not aggregate. Different worker counts; no matched single-core comparison with integer path. Separate checker verifies 21 frozen factor/CRT receipts and rejects 21 altered counts; raw-table scalar evaluator at fresh prime 65521 matches all 17 distinct tested contexts. 84 randomized pointwise and batched residue controls (including zeros and isolated variables) pass. Total original slice coverage 3/8192, 8189 outstanding. No full count.

Archive CIPC114-batched-modular-arithmetic.zip SHA256 faaa8e7b524f221cf7bf3992d906d5cddd7bf7e1299b79b04d02337e4cebc5e8 contains source, parent archive, factor certificates, all counts/residues, controls, separate verifier, replay instructions and checksums. Archive supplied in conversation, not committed here.

Next: match repeated isolated-process benchmarks for batch widths, tighten count bounds by exact mini-bucket upper bounds, plan sharded production runs with authenticated receipts and Rust 1.81. No full w48 or P=NP claim; main unchanged.
