# CIPC105 — recursive representation floor, exact content and residual functions
Date: 2026-12-09. Local exploratory Python/NumPy integer experiments. Native software acceptance PENDING; independent replay NOT_RUN. Source artifact and exact code/results are included in the conversation archive. No executable source changes or full frontier computation.

## Mathematical construction
For a nonnegative integer matrix A, take nonzero row/column contents (GCDs, unit on zero rows/columns), divide exactly and record A_ij=d_i e_j B_ij. Extract row then column or column then row and charge the vectors. The resulting B may still contain an arithmetic function. For a nonzero pivot p=B_uv, define P_ij=floor(B_iv B_uj/p) and E_ij=B_ij-P_ij. Exact replay B=P+E. Alternatively P_ij=B_iv+B_uj-B_uv. Apply scalar GCD, axis content, multiplicative or additive predictors recursively to E, with bounded depth 3 and greedy selection by actual encoded bytes. All divisors, pivots, row/column vectors, residual entries, sparse bit masks, tags, record lengths, tile coordinates and shape metadata are included. Common CIPC104 factors and executable code are excluded equally in all arms. Test all 32x32 tiles of the first largest residual table in each w28 core and deterministic SHA-seeded 32/4096 tiles of the first largest w48 slice-0 table. XZ preset 1 on each complete stream, identical comparison. Not an absolute minimum or a lossless compression theorem for arbitrary inputs.

## Experimental results
All 84 randomized controls and two planted full-rank structured examples passed. All 1,081,344 tested entries (1,056 tiles) decode exactly in each arm; full source contraction matches three complete w28 reference counts and original hosted w48 slice-zero count. Observer is read-only; no contraction entries removed.

| Case | cells | raw bytes | tile GCD bytes | recursive without axes | axis content | axis recursive |
|---|---:|---:|---:|---:|---:|---:|
| w28 bank |524288|4560284|3214994|3055424|2663643|2387510|
| w28 unseen1 |262144|1868514|1503774|1456551|1288020|1245494|
| w28 unseen2 |262144|2810596|2077614|1997116|1758244|1748074|
| w48 slice0 sample |32768|539326|351138|341360|289342|282159|

| Case | XZ raw | XZ tile GCD | XZ recursive without axes | XZ axis content | XZ axis recursive |
|---|---:|---:|---:|---:|---:|
| w28 bank |2941824|1308236|1522120|865204|1241232|
| w28 unseen1 |1238140|1036556|1095852|1063592|1061900|
| w28 unseen2 |2148416|1793936|1823524|1567368|1562704|
| w48 slice0 sample |413080|303192|310008|259192|256248|

Across three complete w28 largest matrices, direct recursive-axis representation totals 5,381,078 bytes vs raw 9,239,394 and scalar tile GCD 6,796,382. The corresponding all-case XZ axis-content-only total is 3,496,164 vs XZ scalar-GCD 4,138,728; axis recursion increases aggregate XZ bytes to 3,865,836. Unseen1 prefers ordinary scalar GCD under XZ. Do not confuse direct representation size with XZ size, peak RAM, speed or a complexity result. The axis/content predictor search is slower than raw encoding and must charge discovery and replay. Full timing fields in RESULTS.json. The w48 representation test samples 0.78125% of one 4,194,304-entry output table, not the full frontier or whole table.

## Direct contraction probe
Use exact fraction-free identity p B=col row^T+E, E_ij=p B_ij-col_i row_j. This avoids the nonseparable floor in the stored predictor. With separable exterior weights X,Y including d,e, p sum B_ij X_i Y_j=(sum col_i X_i)(sum row_j Y_j)+sum E_ij X_i Y_j. Exact final division by p required. Applied deterministic nonconstant weights to same tiles; all matched direct contraction. Every tile has exactly 63 zeros (the pivot row and column only), 961 nonzeros; zero exact rank-one tiles. 66,528 zeros/1,081,344 entries; multiplication count saves 61 per tile (2048 -> 1987, 2.98%), excluding discovery, integer size and final division. The fraction-free residual has roughly twice the retained integer bits of the axis-normalized input. No meaningful contraction speedup established; exterior weights are restricted to a separable toy environment, not an arbitrary dense elimination bucket. A floor in storage does not imply a floor in arithmetic complexity.

## Provenance
Frozen CIPC98 root ZIP SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5; pilot ZIP SHA256 078b4502d3520d5c10d12dd13345e74504ec1162da2032eb91400521d1db0c60. CIPC104 branch_content.py SHA256 45f42795de352676f4147af2b669573f17ba3bc5b9b8e84561fa4434c5bce65a. CIPC105 floor_search_v2.py SHA256 027c96cc314801686f83bc3af173d5a7f269898e00b2a8b858dc6793db07483d; operator_probe.py SHA256 3f1bb1db3bce5c898b2eada4c128c9b9d0a6ce85dfdcaffbf2fd56513f0435a3; RESULTS.json SHA256 26c7dfff52a55caba803a723b7251736b8086fa32f1388241dad45234f021674. Complete archive CIPC105-recursive-representation-floor.zip SHA256 70669372a8a71e5f80f5c029b589f3179d2f6b0df994bd3c10f4b307af5484b6 includes parent sources, certified-order records, frozen source artifacts, scripts, results, checksum manifest and replay instructions; all entries verified. No full w48 independent CRT verification.

## Next mathematical target
Evaluate a different representation class rather than indefinitely repeat dense rank-one residuals. Test multiscale/blockwise separable valuation functions, choose partitions from source dependencies, and charge full costs including recursive leaf data and search. Require whole-table and streaming contraction replay with measured peak RSS, compare against matched exact-treewidth elimination and native normalized arithmetic. An exact content representation is valuable even when slower, but only a transform that avoids materialization or arithmetic work can lower the computational floor. Preserve the measured negative residual-density evidence; no P=NP claim.
