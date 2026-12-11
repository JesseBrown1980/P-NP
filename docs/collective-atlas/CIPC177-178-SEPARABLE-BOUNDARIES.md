# CIPC177–178 — Exact separable global boundary functions

2026-12-11. Resume the original source-frozen w28/w48 networks. Original production archive SHA-256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. Original CNFs checked against manifest and local factors independently rederived by the CIPC174 extractor. Exploratory Python arbitrary-precision integer diagnostics outside native runtime.

## Mathematical construction

For a boundary scope S represent its function as sum_r g_r product_(j in S) p_(r,j)(x_j), where each unary row p is a nonnegative integer pair of gcd one. A zero unary row annihilates the term. Retain integer scalar content g, intern identical ordered tuples of rows and sum their scalars. In eliminating variable v, restrict original pair factors directly at v=0 or 1, restrict existing separable terms at v, multiply term sets, normalize rows and sum the two branch dictionaries. Do not expand a pair factor into indicator terms before restriction: initial exploratory version hit the term cap because of that unnecessary expansion. No dense boundary tensor in producer.

Exact independent verifier: retain disjoint original factor ownership sets and eliminated interior vertex sets. Enumerate all assignments of the interior vertices only (at most 12 or 16 in these experiments), directly multiply original internal factor scalars and boundary incident unary rows, extract gcd and compare the entire canonical term dictionary. Thus the two functions agree for every boundary assignment by distributivity, not by enumerating those assignments. Canonical here means sorted coordinates and primitive row tuples, not unique minimal tensor rank. Verify source ownership partition at every completed elimination. Modified scalar control rejected at every completed step. Initial 5 w48 tensors separately expanded for verification only, all 5652480 coefficients covered by five matching prior dense stream SHA256 digests. The larger tensors were NOT individually evaluated. The checker does not prove a general worst-case bound.

## Original w48 result, cap 16 interior variables / 65536 terms

| Step | Eliminated address | Width | Interior vertices | Exact terms | Equivalent dense entries |
|---:|---:|---:|---:|---:|---:|
|5|197|22|1|2|4194304|
|6|31|26|2|4|67108864|
|8|2358|28|2|4|268435456|
|10|1529|34|3|8|17179869184|
|12|265|36|12|4096|68719476736|
|13|275|35|13|8192|34359738368|
|14|293|34|14|16384|17179869184|
|15|298|33|15|32768|8589934592|
|16|338|32|16|65536|4294967296|

All 16 complete term dictionaries match the independent original-factor expansion; 127014 interior assignments enumerated by verifier, 128250 producer term-pair combinations. Sum of equivalent dense table cardinalities 154978893824, NOT a count of individual numeric comparisons. Step 6 uses 37 original factors, four terms and 212 scalar/unary slots, excluding addresses and metadata. Step 12 uses 238 original factors and 299008 scalar/unary slots. Latest step uses 313 factors and 4259840 scalar/unary slots; peak live logical slots 4262430 across all factors. One 16-step run elapsed 10742643373 ns including source extraction, planning, producer and independent verifier, peak RSS 656480 KiB. No matched dense width36 baseline, so no speedup ratio. Smaller cap12 w48 run completed 12 steps, elapsed 890448170 ns and 123808 KiB peak RSS. First three w28 controls at cap12 each complete 12 steps (7474,4650,4328 independent interior assignments respectively), then HOLD; their prior CIPC175 complete counts remain valid, not recomputed by this method. w48 next address348, output width31 and interior17 exceeds cap; 32 boundary vertices remain. No new complete w48 slice/fan-in coverage or full model count. Term count doubles here, so this representation does not establish asymptotic improvement.

Native candidate native/src/collective_separable_boundary.rs uses checked u128, width48, term cap4096 and product-pair cap4194304, recursively eliminates registered pair and prior sum factors, direct assignment PLAY. Original width26 fixture uses all 37 transcribed source pair factors, eliminating 375 then 31, expects 4 terms and 729 direct source-coordinate comparisons plus invalid address and overflow refusals. Source head 758fa5d6e9cafe32d0261146de1900358ce055a8; native acceptance pending. This kernel is not arbitrary-precision and does not yet replay width36.

Replay archive CIPC177-178-separable-boundary-replay.zip SHA-256 5077a3c919b2cf5370bb92c072bcd182e32502c298f7cbe79a7f056f6180ed03; manifest and ZIP integrity verified. Requires original archive and NumPy. No Python executable added to repository. Prior FN044 native and independent archive jobs PASS, run48777563199 and documentation head48777826019. Next: adaptive choice of separable vs block function representation, factor subexpressions of growing term families, hybrid separator selection accounting for both interior and boundary dimensions, arbitrary-precision or certified CRT native path, and atlas regeneration. Historical Pi, full augmented Yang–Mills, w48 full count and arbitrary-CNF complexity remain open.
