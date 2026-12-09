# CIPC111 — prime signatures and frontier rank
2026-12-09. Exploratory integer-only Python/NumPy. Parent CIPC110 archive SHA256 78c5ff693346d1c18431c6794d4d7fe3d3e4b72b3acc05b11840f25918ede1fc and source archive SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5 matched. Parent direct local verifier rerun, normalized complete w28 counts replayed 3/3 using parent contraction. No native Rust 1.81 or external audit.

All raw positive pair tables factor over 2,3,5,7 (bank uses first three). For each prime expand valuation as constant + unary terms + pair terms using the four table cells, exact signed integer coefficients. Full weight is product of prime powers; final exponents nonnegative. Int32 exponent operations safe here: each raw table value <=64 and each prime valuation <=6, coefficient absolute sum <=54 per factor, 572*54 <2^31. Terminal histogram groups equal exponent vectors, multiplies by integer multiplicity, and sums exact arbitrary-precision products after factoring componentwise minima. All 12 newly chosen slices (16 free variables each, 786432 assignments total) agree with exact raw table integer elimination and separate modular elimination/CRT with trial-division verified primes below 2^30 and product exceeding rigorous bound 2^16 * product(max conditioned factor). 12 altered counts rejected. w48 needs 37 primes per slice (bounds 1086,1087,1090 bits). Not the previously hosted slice zero or full w48.

| case | distinct terminal weights in three 65536-assignment slices |
|---|---|
|w28 bank|16569 / 18906 / 20263|
|w28 unseen1|26013 / 25833 / 27427|
|w28 unseen2|25369 / 32641 / 27590|
|w48|53841 / 55034 / 46539|

Histogram slower on every slice (w48 producer 198–216 ms vs raw contraction 1–3 ms rounded down; separate CRT all 12 slices elapsed 1.56s whole process). Raw contraction timing excludes restriction/order and histogram timing excludes initial coefficient setup. Producer peak RSS 284560 KiB, CRT process 98056 KiB, not matched per-arm.

For assigned variables x and remaining variables y, residual unary shift vector S(x)=C^T x, where C is the rectangular cross-interaction exponent matrix with one row per assigned variable and columns (remaining variable,prime). Two prefix weights are proportional as functions of y iff shifts equal. Full row rank modulo 101 implies full row rank over Q, hence no distinct binary prefixes share shifts. All 80 tested partitions (five per size 8,12,16,half in each case) full row rank; w48 24-variable halves therefore have 2^24 distinct signatures each. First 8/12/16 min-fill prefixes explicitly enumerate 256/4096/65536 distinct shifts in every case. Symmetric 24-variable complete-graph control with tables [1,2,2,3] reduces 65536 prefixes to 17 shifts, as expected. Rank test not universal across partitions or representations. No general exponential lower bound.

256 seeded min-fill/min-degree/mixed heuristic orders evaluated on original w48 graph. Best min-degree seed 1 yields width 35 and 142618279935 summed output entries vs parent width 36 and 159273861119. Exact graph replay confirms order census, not a contraction execution, no optimality claim.

Archive CIPC111-prime-signatures.zip SHA256 a4a050649e42ec1706509bff71f177fa61a28d92c0b8e7bf2a43842ef73f5d31 includes source, parent archive, RESULTS.json, RANK.json, CRT.json, ORDERS.json, W28-REPLAY.json, control and timing logs, README and SHA256SUMS. Archive supplied in conversation, not committed here.

Next: avoid equality-only frontier merging for tested partitions; seek exact complement/permutation symmetries or other functional laws, test improved cutset scheduling and matched integer normalization, then independent CRT of prior hosted slice and complete w48 if feasible. No absolute floor or P=NP claim.
