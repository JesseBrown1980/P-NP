# CIPC-24 — selective functional amplification and 19M checkpoint
Protocol a1139252afc4c59f25cf137766cf4ecc74d94703 committed before execution. C=3^16=43046721 throughout. Separate experiments; no use of constraint results for mining predictions.

## GF(3) structured control
36 systems: 12 rank16 unique, 12 rank12 with 81 solutions each, 12 inconsistent. Row-operation witnesses E[A|b]=R, rank, particular solutions, kernel vectors and inconsistency witnesses verified. Direct elimination avoids enumerating 43M assignments. The selective projector onto satisfying assignments is idempotent, but this fact alone does not cheaply compute its support for arbitrary constraints. Standard elimination, not a new P=NP method.

## Generic constraint search
48 seeded fixtures, 16 ternary variables, 120 forbidden pairs and 90 forbidden triples per fixture. 24 planted SAT, 24 unplanted (1 SAT, 23 UNSAT). Same propagation, fixed order vs gain-weighted adaptive branching; unresolved length2 constraints receive gain A, length3 receive 1. 288 solver outcomes match separately implemented fixed-prefix search and SAT witnesses verified. No oracle solution given. Totals:
gain | nodes | clause inspections | elapsed ns
0 | 814 | 220715 | 136411757
1 | 444 | 143475 | 56908745
3 | 408 | 135883 | 51842688
9 | 380 | 131279 | 54233651
27 | 381 | 131469 | 50327164
81 | 381 | 131469 | 50683995

Gain9 reduces nodes by 53.32% vs fixed and 14.41% vs gain1; clause inspections down 40.52% vs fixed, 8.50% vs gain1. Single timing per run, ordered execution, local Python, no native baseline; gain27 fastest observed, no promotion. This is bounded weighted branching, not a certified generic jump or asymptotic improvement. Full fixtures and source retained.

## Coin checkpoint
Parent 18020000 records SHA a0996f93863a40d6ca7dd0d02289239d54c0d3fed14ab146b8ae379f4793a62b. Final 19010000 SHA f6a98fcd31f7fb0b24301643e8e94c14f00d56dce27582eac88056da2e323f5a; cumulative attempts 4865079886. Three bounded batches 18439000,18864000,19000000. New 10k evaluation: fixed 1017, random 1020; 18M gate1 1013, 19M gate1 1012, both gate2 1015, gates3/9/27 1017. Gate1 19M wins/losses vs fixed 5/10, exact paired p=0.3017578125; zero corrected passes. 17941 sampled canonical attempts,320 sample ranking checks, all accepted holdout hashes checked. Contexts known before freeze; shared SHA backend, no independent external blinding. Rank SHA 914c93e19ad86466d4c1781775764674d6d30e876e770ba11bfc082cf75189be.
Authenticated 18M bank + delta -> 19M bank, all 99980 ranking/gate checks matched reference. Final 12017921 keys,12025221 observations, SHA 9da81c2270698ef716d91cd88f2d989efbccbc7959a7e39d08666c89411cbfff. Delta 632091 keys,632114 observations SHA 9b27dca0d722ff81e1d602bea0a7d92452b351fa29261156ae7d25dbfcbb153d. Occupancy thresholds 1..9: 10490713,1398213,127065,8710,492,28,0,0,0. Coverage 24.3705275%. Archive ZIP SHA a2b9d7fb221cc22af6dc0b9a922274d66f78d75012fbfd23021b1e078968da7f. Two parts and manifest uploaded to [Drive](https://drive.google.com/drive/folders/1O7-0A-IzoHSv_qU22hixqSKZ6DYvlRDu). Append tail to verified parent; restored19 not included, use parent bank+delta. Native Rust unavailable, no original Shadow Play invocation, no P=NP or cryptographic advantage, no background execution.

Next: 20M checkpoint; preregister gain9 and gain1 comparison on new 16-variable constraint fixtures at varying densities, measure complete work and certificate reuse across equivalent instances, maintain matched controls. Do not interpret amplitude saturation as complexity proof.