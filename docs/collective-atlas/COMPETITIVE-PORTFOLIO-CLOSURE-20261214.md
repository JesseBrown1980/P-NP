# Competitive execution and exact closure

For k deterministic exact solvers with resumable unit-cost steps, round robin until first completion uses at most k min_i W_i steps, assuming positive integer completion costs W_i and no uncharged setup. Proof: after m=min_i W_i rounds every lane has received m steps unless a lane already finished. The bound excludes scheduling, memory and verification only if those are separately reported; a real end-to-end claim must charge them. If verification can fail, define completion as accepted result and include verification in each lane. No general polynomial bound follows.

## Source-specific integration
Do not repeat CIPC209 ordinary count. Current main README identifies CIPC244 weighted contraction from the CIPC203 fixed six-slot weights and 572 original local tables. Reuse authenticated primitive IDs, GCD extraction and source-only integer norm bounds. Compare existing direct, dependency-table and collective contraction plans with setup, retrieval, bit arithmetic, peak live bytes and verification charged. Do not silently treat a big integer operation as constant cost.

## Universal closure obligation
A representation family must have polynomial initialization, polynomial total live representation size, polynomial bit-cost combine/eliminate, polynomial operation count and exact polynomial recovery for arbitrary CNF. If all hold for exact counting, #SAT is in FP and P=NP. Source-specific DAG reuse is not universal closure. High treewidth alone is not a universal algorithm lower bound. Finite address capacity does not bound lookup work.

## Negative controls
Use non-affine dense factors, unequal lane costs, setup-dominated cases, rejected certificates, and a family with growing intermediate representation. Report HOLD cases. Preserve existing accepted receipts; no new benchmark result claimed here.
