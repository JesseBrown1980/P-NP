# CIPC103 — source-derived prime-valuation content certificates
2026-12-09. Exploratory Python/NumPy integer arithmetic. Native acceptance pending; independently replayed full experiment not yet available. The same source code tested locally is registered by exact blob 740d8a1605f508adf1491a5936c6de979b7af055 (SHA256 29adf72748d7187ee3b78beedc5d0567c4bdedca17f9a6ac8e34798447a47001).

## Mathematical construction
For each factor T_i, maintain small nonnegative integer certificate tables h_{i,p,j} such that v_p(T_i(x)) >= sum_j h_{i,p,j}(x); v_p(0)=infinity. Initialize from exact prime factorization of the original small factors after extracting their common GCD. For each eliminated variable v, form S(y)=sum_{b=0,1} product_i T_i(y,b). The valuation of a sum is at least the minimum valuation of the summands, and valuations of products add. Therefore v_p(S(y)) >= min_b sum_{i,j} h_{i,p,j}(y,b). Split the certificate tables containing v into groups of bounded total scope (cap 8 or 12); sum of groupwise minima is a lower bound on the minimum of the full sum. Carry tables not containing v unchanged. Sum the individual minima of the resulting small tables to obtain L_p, hence D=product p^L_p divides every S(y). Subtract the individual minima from each small certificate table; these residual tables certify the next normalized factor S/D. Scale D is accumulated exactly outside the contraction. Zero source factors may use lower bound zero. No unproved Skolem/Ridout theorem is used. This derives from source valuation metadata, not output-table GCD scans. Actual output table is still computed and then divided; entry work and treewidth remain unchanged. Source-only metadata can miss extra p-adic cancellation in sums; full-GCD arm remains valuable.

## Exact results
Source artifact 16228962279, run 48185277801, frontier-root ZIP SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. Pilot ZIP SHA256 078b4502d3520d5c10d12dd13345e74504ec1162da2032eb91400521d1db0c60, probe-0 exact count authenticated against source CNF hash and slice id. Local full result JSON SHA256 07d17ab9dc9737aafa1f1757bfc3ee7fd3350f9007bcf6a7ef67c774de2b483c. All 84 random controls and one planted correlated-valuation control pass; controls check divisor validity at each entry. All w28 arms match known complete counts, all three w48 slice-0 arms match original hosted count. Each row is one separate process, time includes bit-size instrumentation, excludes extraction. RSS is process high water. Retained bits sum output entry bit lengths at creation, not peak storage. No inference about full w48 runtime from one slice.

| Case | Arm | cap | entries | ns | RSS KiB | retained bits | output GCD calls | certificate entries |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| w28 bank | baseline |8|1896959|1229e6|264092|260085798|0|0|
| w28 bank | full gcd |8|1896959|1392e6|222728|169322881|1890127|0|
| w28 bank | source |8|1896959|1110e6|231916|237392095|0|23020|
| w28 bank | source |12|1896959|1342e6|228232|227767588|0|211126|
| w28 unseen1 | baseline |8|1269247|570e6|187168|148766406|0|0|
| w28 unseen1 | full gcd |8|1269247|743e6|160468|96813118|1269246|0|
| w28 unseen1 | source |8|1269247|629e6|164072|123332738|0|22570|
| w28 unseen1 | source |12|1269247|627e6|162572|115064904|0|130764|
| w28 unseen2 | baseline |8|877567|377e6|156788|95711534|0|0|
| w28 unseen2 | full gcd |8|877567|515e6|153576|63425892|874136|0|
| w28 unseen2 | source |8|877567|432e6|153704|78991561|0|21478|
| w28 unseen2 | source |12|877567|430e6|153748|74944388|0|141802|
| w48 slice0 | baseline |8|17504319|16543605342|1756376|5805972273|0|0|
| w48 slice0 | full gcd |8|17504319|18126224024|1282044|3007949797|17504319|0|
| w48 slice0 | source |12|17504319|15992901901|1467208|3803051423|0|296860|

w28 times rounded to milliseconds. w48 SHA256 of decimal count cc2fa4fa97fedef2993e4ebdfefec3a9b75ab66fc5c3613f8b594238d2278728, max retained integer bits baseline/gcd/source 906/380/432. Source arm performs 1067 small source GCD calls and 17504319 exact output divisions. Full gcd reduces retained bits 48.19%, peak RSS 27.01%, runtime +9.57%. Source reduces retained bits 34.50%, RSS 16.46%, runtime -3.33% single trial. All arms have the same 17504319 entries. This is arithmetic and resource improvement, not complexity reduction. Keep both. Next investigate branch-local divisors and cancellation certificates, then native Rust matched runtime and memory; no full frontier recomputation or CRT admitted by this result.

Reproduce with downloaded frontier-root ZIP and NumPy: python research/collective-coin/cipc103/source_content.py --controls ; then python research/collective-coin/cipc103/source_content.py --zip frontier-root.zip --orders research/collective-coin/cipc103/ORDERS.json --case net_dense_w48_unseen_r2 --mode source --cap 12 --slice 0 . Other arms use --mode baseline or gcd; w28 cases use IDs above. Frozen CIPC94 orders retained in ORDERS.json.
