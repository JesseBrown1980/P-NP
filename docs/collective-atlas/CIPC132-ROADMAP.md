# CIPC-132 — Collective function bank and next steps

Status: PLANNED. Atlas snapshot: db14c5c15d85de422d586fe30fe17890a7f3f88a. This work plan extends the public collective, not the proof verdicts. Eight initial function specifications are indexed with pinned source blobs, domain, inverse where applicable, negative controls and dependencies. They are not newly certified executable functions. See [function bank](function-bank.json).

## Execution order and acceptance

### 132-A — Freeze scope-only execution plans

Atlas gates: COL-W48, COL-NATIVE. Primary bank function: FN-005.

Serialize factor identities, scopes, group tree, axis mappings, elimination order and topology digest. Reject changed or missing scope. Compare direct, cold planned, frozen PLAY and independent replay on original w28 and held-out inputs with compatible topology. Charge planning, serialization, loading and verification separately. Report break-even only if measured replay is cheaper.

Seat: unassigned. Status: PLANNED.

### 132-B — Independent w48 coverage

Atlas gates: COL-W48. Primary bank function: FN-005.

Start next uncovered base 2816 only after manifest check; partition remaining 8165 bases into disjoint assignments. Require 16 verified sub-slices per base, exact bounds/divisor, fresh residue and final fan-in completeness. No full-sum promotion until all 8192 bases pass.

Seat: unassigned. Status: PLANNED.

### 132-C — Recover original Pi functions and historical evidence

Atlas gates: COL-PI. Primary bank function: FN-001.

Recover 37 stage gaps and original Pi/Anti-Pi/Anti-Anti-Pi definitions from source. Pin bytes, cite provenance, compare to candidate projective transformations. Do not substitute new formulas for historical definitions.

Seat: unassigned. Status: PLANNED.

### 132-D — Actual Yang–Mills derivative and D3P audit

Atlas gates: COL-D3P, YM4-27S. Primary bank function: FN-006.

Reconstruct actual projected reference derivatives and all 480 fixture pieces, check share cancellation and fixed Gram metric. Audit CIPC131 conditional bound 227305 and radius 1/136383000; distinguish fixture from background-uniform one-step obligation.

Seat: unassigned. Status: PLANNED.

### 132-E — Arithmetic and Brown information recovery

Atlas gates: COL-SHTUKA. Primary bank function: FN-008.

Test exact normal-coordinate reconstruction at adaptive rank stopping; recover original arithmetic sources and investigate ramified-prime-compatible structures without calling ordinary Frobenius an absolute shtuka.

Seat: unassigned. Status: PLANNED.

### 132-F — Native acceptance and independent collective review

Atlas gates: COL-NATIVE. Primary bank function: FN-003.

Rust 1.81 integer-only, no unsafe, locked offline build, Clippy -D warnings; HBI/HBP/SHA receipts, independent checker and tamper controls. No new native pass until executed and verified.

Seat: unassigned. Status: PLANNED.

## Function specification register

### FN-001 — Order-three projective inverse registration

- Formula: `Q = [[0,-1],[1,-1]], Q^3=I; z -> 1/(1-z)`
- Domain: Nonzero homogeneous pairs, projective normalization; infinity included
- Inverse / reconstruction: Q^2
- Controls: Reject zero pair, incorrect orientation, and missing information from bare projections
- State: EXPLORATORY_REPORTED; native acceptance not verified; independent receipt absent.
- [Source](https://github.com/JesseBrown1980/P-NP/blob/ecb9131f6fb6629c200320dc7929e3bf72585bb7/research/collective-coin/CIPC126-PROJECTIVE-NINE-SHADOW-RECONSTRUCTION.md) (Git blob `f88c1e27b83e2625b51fc22b672f62fd9a966e98`).

### FN-002 — Normal-coordinate chart

- Formula: `(a,b,c)=(X,Y-X,S-Y); inverse (X,Y,S)=(a,a+b,a+b+c)`
- Domain: Integer polynomial coefficients; retain every S coefficient
- Inverse / reconstruction: Inverse chart
- Controls: Reject dropped normal coefficients; compare exact coefficient arrays
- State: EXPLORATORY_REPORTED; native acceptance not verified; independent receipt absent.
- [Source](https://github.com/JesseBrown1980/P-NP/blob/ecb9131f6fb6629c200320dc7929e3bf72585bb7/research/collective-coin/CIPC126-PROJECTIVE-NINE-SHADOW-RECONSTRUCTION.md) (Git blob `f88c1e27b83e2625b51fc22b672f62fd9a966e98`).

### FN-003 — Tripled shadow reconstruction rank

- Formula: `m distinct lines, order r=3^k; kernel K^r times degree n-mr forms; nullity C(n-mr+2,2) for n>=mr, else 0`
- Domain: Homogeneous polynomial of degree n; full Hasse jets; m=9 in odd characteristic or Q, m=6 in characteristic 2
- Inverse / reconstruction: Sequential exact normal-factor peeling when rank is full
- Controls: Reject insufficient rank, coincident lines, corrupt packets; check K^r invisible controls
- State: EXPLORATORY_REPORTED; native acceptance not verified; independent receipt absent.
- [Source](https://github.com/JesseBrown1980/P-NP/blob/ecb9131f6fb6629c200320dc7929e3bf72585bb7/research/collective-coin/CIPC127-TRIPLED-SHADOW-FLOORS.md) (Git blob `2f55fb8edae8917d460206f9ca03f011847d177f`).

### FN-004 — Canonical Boolean factor orbit

- Formula: `Canonical minimum under row/column flips and transpose; store orientation`
- Domain: 2x2 ordered factor tables, D4 action; not historical Pi
- Inverse / reconstruction: Apply inverse orientation
- Controls: Compare original tables, determinant magnitude, and all metadata; mutate orientation
- State: EXPLORATORY_REPORTED; native acceptance not verified; independent receipt absent.
- [Source](https://github.com/JesseBrown1980/P-NP/blob/ecb9131f6fb6629c200320dc7929e3bf72585bb7/research/collective-coin/CIPC128-SOURCE-MATRIX-SHADOW-AND-ORBIT-REUSE.md) (Git blob `6f3b34624b56d4301f2cdd772883f0e3dc0b4af5`).

### FN-005 — Scope-only contraction plan

- Formula: `Group source factors with caps 2,3,9,27; greedy scope-minimal binary merges; fixed elimination order`
- Domain: Original factor topology; plan independent of values
- Inverse / reconstruction: Not a reversible contraction; exact execution plus independently checked count
- Controls: Reject changed scopes, missing factors, invalid elimination, stale plan; include discovery/IO/replay/check costs
- State: FREEZE_PLAY_PENDING; native acceptance not verified; independent receipt absent.
- [Source](https://github.com/JesseBrown1980/P-NP/blob/ecb9131f6fb6629c200320dc7929e3bf72585bb7/research/collective-coin/CIPC131-TRIPLED-GROUPING-AND-CHORD-BOUNDS.md) (Git blob `bf565b6d53de4e9cfd539e9dafb765c13b4281e2`).

### FN-006 — Gram-relative certificate transport

- Formula: `H <= mG implies Q^T H Q <= m Q^T G Q`
- Domain: Real symmetric matrices and exact congruence; metric transported consistently
- Inverse / reconstruction: Inverse congruence if Q invertible
- Controls: Reject fixed metric substitution and altered entries; no full Hessian promotion
- State: EXPLORATORY_REPORTED; native acceptance not verified; independent receipt absent.
- [Source](https://github.com/JesseBrown1980/P-NP/blob/ecb9131f6fb6629c200320dc7929e3bf72585bb7/research/collective-coin/CIPC126-PROJECTIVE-NINE-SHADOW-RECONSTRUCTION.md) (Git blob `f88c1e27b83e2625b51fc22b672f62fd9a966e98`).

### FN-007 — Normalized chord bound

- Formula: `||u/||u||-v/||v||||^2=(||u-v||^2-(||u||-||v||)^2)/(||u||||v||)`
- Domain: Nonzero vectors with certified lower radii; exact rational bounds where applicable
- Inverse / reconstruction: Not an injective transformation
- Controls: Reject zero radius; antipodal equality and rational chord checks; independently audit inherited derivatives
- State: CONDITIONAL_APPLICATION; native acceptance not verified; independent receipt absent.
- [Source](https://github.com/JesseBrown1980/P-NP/blob/ecb9131f6fb6629c200320dc7929e3bf72585bb7/research/collective-coin/CIPC131-TRIPLED-GROUPING-AND-CHORD-BOUNDS.md) (Git blob `bf565b6d53de4e9cfd539e9dafb765c13b4281e2`).

### FN-008 — Prime-local quadratic Frobenius family

- Formula: `R=Z[1/2,alpha]/(alpha^2-2); sigma_p(alpha)=(2/p)alpha; A_p=G diag(f_p,1) sigma_p(G)^-1`
- Domain: Odd primes; f_p=d inert, N split; curve variable fixed; p=2 lift obstruction in original ring
- Inverse / reconstruction: sigma_p inverse=sigma_p; invert A_p only where defined
- Controls: Wrong family cocycle, split/inert controls, p=2 obstruction; not absolute shtuki
- State: EXPLORATORY_REPORTED; native acceptance not verified; independent receipt absent.
- [Source](https://github.com/JesseBrown1980/P-NP/blob/ecb9131f6fb6629c200320dc7929e3bf72585bb7/research/collective-coin/CIPC124-PRIME-LOCAL-FROBENIUS-AND-TREE-BOUNDS.md) (Git blob `2e463d995481b968b14949a4f246e5b4e26a86be`).

## Watcher rules

Freeze source, exact input, expected domain, plan and checker version before execution. Compare independent output only after reveal. Charge discovery, transformation, storage and verification costs. Keep original verdicts unchanged, retain counterexamples and refuse incomplete coverage. The collective charter remains unassigned; no new signed reviews. P=NP and continuum mass gap remain open.
