# CIPC221 — normalized scalar and nonscalar extension-ring coverage

## Source and exact arithmetic

Uses all 572 authenticated original w48 factors (1,144 real incidences), accepted CIPC217 packing, CIPC219 uniform valuation floors and CIPC220 scalar normalization. Original archive SHA-256 `4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5`; CNF SHA-256 `7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9`; ordered table SHA-256 `b378faf32ed1018113138a05073409564a792a4c6430eac05c728f1544925cf4`.

The local independent reference reconstructed the original CNF table registration, expanded uncancelled rational packet numerators using integer coefficient arithmetic in Z/(2^p)[X]/(X^4+X+1), and applied an independent dynamic min-fill contraction. It tested every binary-coordinate residue lift z = sum_{j=0}^3 z_j X^j, z_j in {0,1}, at length-four packets, group counts 32 and 64, nodes t=1,2. All 64 sample tables were evaluated at 24 local bits, then divided by their individual common powers of two (each <8), retaining 16 normalized bits. The sum D of local valuations is a symbolic global shift: the original sample is 2^D times the normalized sample. The native candidate cross-multiplies every packet entry against its uncancelled numerator modulo 2^(24+v2(denominator)), and checks all local table entries against a separate Boolean-selector formula. No new Python executable is added to this repository.

For each normalized precision p=4,8,16, remove irrelevant axes, factor each separable two-variable table with a verified unit pivot, and perform exact ring-valued elimination with cumulative valuation extraction. A unit is an element nonzero mod 2 in the residue field F16; its inverse is computed by CIPC213 Newton lifting. Each separated table is reconstructed entry by entry. During contraction, each extracted common power is tracked and restored; if the cumulative shift reaches p the result is rigorously zero. If output-scope width exceeds 12 or intermediate output-cell budget exceeds 32,768, stop before allocation and report REFUSED, never zero. The remaining normalized coefficients at p=16 also yield truncated local valuation costs, and cap-6/10/14 min-sum relaxations certify lower bounds on every assignment product. A refused contraction can be proved zero only if the valuation bound is at least p. The bound is sample-specific.

## Independent reference results (native acceptance pending)

| Normalized bits | Exact elimination zeros | Additional bound zeros | Unresolved |
|---:|---:|---:|---:|
|4|36|0|28|
|8|4|2|58|
|16|4|2|58|
|Total|44|4|144|

All 36 exact successes at 4 bits comprise all sixteen lifts for t=1 at each group count, plus z=0 and z=1 for t=2. At p=8 and p=16 the four exact successes are the four z=0 cases; the two additional bound successes are t=2,z=1 for each group count. The t=1 sample floor is 358 for all lifts; t=2,z=0 has floor 358, while the other t=2 samples have floor 336. Thus every registered t=1 lift is zero through 362 bits, but this finite set of evaluations is not a proof of a uniform polynomial coefficient floor of 362. The original degree can far exceed 15, so sixteen evaluation points do not establish full Hermite recovery.

The reference produced 139,574 local table comparisons, 357,223 intermediate output cells (including work before refusals), and 11,820 rank-one table separations counted across the 192 attempts. These are not elapsed-time or total-work measurements. All 192 ordered case receipts, including widths, work, shifts, bounds, exact/elimination status and ultimate proof status, have reference SHA-256 `f2ead761d4dbf0c30c6fdf2bc0a884ea115dc093f88750f917f9384f67b705b0`. Order: group count, node, residue lift 0–15, precision 4/8/16. The Rust native gate must reproduce the exact ordered digest and all aggregates, and pass 96 small exact non-scalar controls (including nonzero answers) and two resource-refusal controls. The hosted HBP artifact retains the 192 individual case rows. The local reference is exploratory independent integer arithmetic; no native PASS claimed until the integrated gate succeeds.

## Next obligation

The 144 unresolved evaluations demonstrate that low-precision scalar success does not automatically transfer to larger normalized precision or nonscalar coordinates. Investigate rank structure and more efficient elimination orders at those precisions, before increasing the cap or attempting full high-precision Hermite reconstruction. Full general recursive contraction, asymptotic reproduction and measured end-to-end acceleration remain open.
