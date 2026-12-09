# CIPC104 — branch-local content and bounded cancellation refresh
Date: 2026-12-09. Research extension of CIPC103. Local Python/NumPy object-integer experiment; native acceptance PENDING, independent replay NOT_RUN. No change to production solver or governance.

## Identities
Keep the CIPC103 invariant v_p(T(y)) >= sum_j h_{p,j}(y), with nonnegative small valuation certificates and v_p(0)=infinity. After global content extraction, select one small scope J (at most six Boolean variables) and group all certificate tables of that scope. Their exact exponent sum e_p(y_J) defines D_1(y_J)=product_p p^e_p(y_J). Since D_1 pointwise divides the output, write S=D_0*D_1*R. Carry D_0 in the global scalar, and reinsert D_1 as a separate small factor with its certificate, alongside R with the selected certificates removed. Distributivity preserves the exact partition function; a subset scope cannot create extra graph edges beyond those of the original output factor. More operands can still increase work.

Second arm: on outputs of scope <=12, refresh v_2 exactly using lowbit for nonzero entries, keeping existing lower bounds on zero entries. This detects extra divisibility caused by addition (e.g. odd+odd). Replace the old p=2 certificate with the refreshed table after removing its minimum exponent. This is a bounded exact output scan, not source-only; every scan and division is charged. All three arms use the same full contractions. No change to the number of main output entries or treewidth is claimed.

## Reproduced local evidence
Source artifact 16228962279, run 48185277801, SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. CIPC103 source SHA256 29adf72748d7187ee3b78beedc5d0567c4bdedca17f9a6ac8e34798447a47001. CIPC94 certified w28 orders. All 84 random small-system controls (including zeros) and two planted controls pass; all nine w28 runs equal the known complete integer. Both w48 runs match hosted slice zero count SHA256 cc2fa4fa97fedef2993e4ebdfefec3a9b75ab66fc5c3613f8b594238d2278728.

| w28 case | CIPC103 retained bits (new matched run) | branch retained bits | branch+v2 retained bits | entries (each) |
|---|---:|---:|---:|---:|
| bank |227767588|206168551|210009120|1896959|
| unseen1 |115064904|106647172|108773425|1269247|
| unseen2 |74944388|68480414|67837624|877567|

| w48 slice0 | elapsed ns | RSS KiB | retained bits | max retained entry bits |
|---|---:|---:|---:|---:|
| CIPC103 original |16543605342|1756376|5805972273|906|
| CIPC103 full gcd |18126224024|1282044|3007949797|380|
| CIPC103 source |15992901901|1467208|3803051423|432|
| CIPC104 branch |20057736765|1330972|3576599356|428|
| CIPC104 branch+v2 |17817526878|1391092|3630835932|412|

Prior CIPC103 reference arms are from the previous local experiment, not concurrent trials; all use the same CNF and slice. Single timings include bit-length instrumentation, exclude extraction, not a statistical speed benchmark. Retained bits sum bit lengths at creation, including additional divisor tables, excluding certificate metadata; RSS includes actual allocations. Both new arms retain exactly 17,504,319 main entries; 29 split factors total 836 small entries; 17,486,398 branch divisions. Source-derived global divisions also charged: 17,504,319 / 17,508,415. No output GCD calls. Both arms 743,270,822 operand reads. Certificate work: 296,860 / 305,052 entries. The cancellation arm refreshes 14,398 entries, improves 5,033 lower bounds, extracts an additional 19 global powers of 2 over its own earlier certificates. Its final result need not be more compact than the branch-only arm, because the selection heuristic and later normalization interact.

Relative to previous source-only w48 reference: branch reduces retained bits 5.95% and RSS 9.29%, runtime increases 25.42%; branch+v2 reduces retained bits 4.53% and RSS 5.19%, runtime increases 11.41%. Relative to original, branch reduces RSS 24.22%. Full GCD retains the smallest measured footprint on this slice. Keep all methods as candidates, with explicit resource trade-offs.

## Artifact and next objective
Local branch_content.py SHA256 45f42795de352676f4147af2b669573f17ba3bc5b9b8e84561fa4434c5bce65a; RESULTS.json SHA256 048fea16e8e0778d697bfcaffb3951b6e94c1de204e1aede6b1fcff8f851f2d3; CIPC104-branch-content-experiment.zip SHA256 188688785242e62d83491366fe3db75c97644bcf66da150d1a3fe251f55e9ae1. Archive supplied in conversation, includes exact code, results, CIPC103 parent source and w28 order records. Executable files remain local, not registered as new repository sources. Rust 1.81 not installed locally. Next derive a native representation with factorized pointwise divisors and exact cancellation certificates, charge operand and division cost, compare peak RSS and run time on the same frozen slices with repeated trials. Then evaluate normalized full-product CRT pilot separately; current complete w48 count remains provisional. No complexity reduction or P=NP claim.
