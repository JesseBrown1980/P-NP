# CIPC220 — normalized full-source scalar contractions above the valuation floors

Uses the accepted CIPC217 packet registrations and CIPC219 coefficientwise floors on all 572 authenticated original w48 factors. Scope is the six scalar samples at z=1 (not the full polynomial, arbitrary extension-ring coordinates, or a Hermite interpolation recovery). Independent local integer reference used uncancelled rational packet numerators and NumPy integer bounded min-sum and modular elimination. No new Python executable is added to the repository. Native candidate independently uses the existing Rust ring arithmetic and verifies each packet value by cross multiplication against the uncancelled numerator.

For each factor table at the chosen sample, compute its minimum valuation d_f using 40-bit modular local arithmetic (all minima <8), divide the local values by 2^d_f and retain 32 normalized bits. The sample is 2^D times the normalized contraction, D=sum d_f. For each normalized entry assign cost min(v2(value),32), including 32 for zero modulo 2^32. The sum of these truncated valuations is a lower bound on each term's true valuation. Bounded min-sum variable elimination (caps 6,10,14 including the eliminated variable) relaxes agreement between mini-buckets, and hence gives a rigorous lower bound on the minimum of that sum. If bound B is obtained, the sample vanishes modulo 2^(D+B), even when B exceeds 32, since each individually capped valuation was a lower bound. This extra divisibility is only certified at z=1.

For the four L=4 cases, additionally perform exact modular contraction at normalized precision 4. Drop irrelevant axes and separate rank-one two-variable tables with an odd unit pivot; verify all four entries. Eliminate variables by live min-fill, extracting common dyadic powers from each output table. Stop with exact zero when the accumulated shift reaches the target precision. A width cap of 12 prevents uncontrolled table allocation. Compare 96 small independent direct-enumeration controls, including nonzero outputs. The recorded output-cell counts cover the elimination stage only, not planning, table construction, or total execution work.

| Groups | L | t | Uniform floor | Sample factor floor | Min-sum cap6 /10 /14 | Certified sample zero through bits |
|---:|---:|---:|---:|---:|---:|---:|
|32|2|1|201|205|38 / 46 / 60|265|
|32|4|1|358|358|0 / 0 / 0|362|
|32|4|2|336|336|10 / 10 / 16|352|
|64|2|1|262|262|24 / 45 / 51|313|
|64|4|1|358|358|0 / 0 / 0|362|
|64|4|2|336|336|10 / 10 / 16|352|

Exact normalized 4-bit modular elimination: L=4,t=1 separates 86/87 pair tables (32/64 groups); both reach zero after 12 output cells, maximum output scope width 2. L=4,t=2 separates 250/252 tables; both reach zero after 1,904 output cells, maximum width 9. The latter exact checks independently confirm zero at D+4, while the min-sum bound establishes the stronger D+16. All 16,640 local entries are independently checked using Boolean selectors; 18 bounded min-sum comparisons and four full-source modular zero contractions are pinned to the independent reference. Native certification pending.

This is a precise scalar-sample optimization and an additional exact arithmetic path. It does not recover the undeformed 303-digit count from ETH samples, prove a uniform bound above CIPC219's floors, or imply a practical acceleration at the much larger recovery precisions. Next extend to additional scalar and nonscalar coordinates with precision-aware elimination, and evaluate whether cancellations or additional normalized structure can reduce the actual Hermite workload.
