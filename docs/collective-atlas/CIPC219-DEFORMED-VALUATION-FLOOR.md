# CIPC219 — full-source deformed polynomial valuation floors

Original w48 source: archive SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5; original CNF SHA256 7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9; ordered source table SHA256 b378faf32ed1018113138a05073409564a792a4c6430eac05c728f1544925cf4. Uses accepted CIPC217 registration. Independent local reference reconstructed the original CNF tables and formed each packet polynomial by expanding its uncancelled integer numerator before cancellation and modular inversion of the odd denominator. The native candidate independently uses CIPC212 dyadic polynomial packet arithmetic.

For each original pair table (A,B,C,D) in low-bit-first ordering, let x,y be its two deformed row forms at T=t+2Lz. For each Boolean assignment of the real column variables present in the two forms, evaluate the polynomial A+(B-A)x+(C-A)y+(D+A-B-C)xy. Its degree is at most 2(2L-1). Independently compare with the original four-row Boolean selector product. Let d_f be the minimum two-adic valuation of all coefficients over all these assignments. Compute each local polynomial modulo 2^32; every reported d_f is below 32, so this certifies its actual minimum valuation. Since each assignment product contains every row factor, every coefficient of F(t+2Lz) is divisible by 2^sum(d_f). The bound holds at arbitrary integral extension-ring coordinates, not merely z=1. No need to enumerate mode tuples to establish zero modulo 2^p when p<=sum(d_f). For p larger than that floor, divide each factor by its certified local power of two and contract the normalized factors at precision p-sum(d_f), then restore the power of two. Computing the normalized higher-precision coefficients and executing that contraction remain implementation obligations. The 32-bit diagnostic itself does not compute such a normalized high-precision result.

| Groups | L | t | Polynomial table cells | Floor exponent | Local valuation histogram (0,1,2,3) |
|---:|---:|---:|---:|---:|---|
|32|2|1|4384|201|415,113,44,0|
|32|4|1|2288|358|352,104,94,22|
|32|4|2|2288|336|352,104,116,0|
|64|2|1|3104|262|390,102,80,0|
|64|4|1|2288|358|352,104,94,22|
|64|4|2|2288|336|352,104,116,0|

All 16,640 local polynomial table cells are compared with the selector oracle. This is a uniform lower bound, not the exact valuation of the full polynomial (cancellation may increase it). It applies to these specific packings and nonzero nodes, not the undeformed original count or all possible nodes. No complete recovery at the much higher precisions required by the published Hermite lemma, nor any end-to-end speedup claim. Native acceptance pending.
