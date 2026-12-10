# CIPC145 — Pascal / anti-Pascal / anti-anti-Pascal directional view experiment

2026-12-10. Candidate coordinate representation only; not a recovery of the historical Pi formula, not a Yang–Mills gauge symmetry, not a compression or complexity theorem.

## Two independent axes

Ternary multinomial layer P_n=(x+y+z)^n, weights n!/(a!b!c!), a+b+c=n. Directional layer uses signed coordinate permutations of a balanced ternary triple. A view is T(x)_i=(-1)^(bit_i(mask)) x_{p_i}, with explicit permutation and sign registration. Weight covariance refers only to the multinomial coefficient on permuted exponents; sign changes of the variables must retain the corresponding monomial sign.

The three cyclic permutations are (0,1,2),(2,0,1),(1,2,0). All six permutations append (1,0,2),(0,2,1),(2,1,0). The mask order is [0,7,1,6,2,5,3,4]; at 6,12,24,48 use 1,2,4,8 masks respectively. The 24-view subset is NOT a subgroup (384/576 ordered products remain in it); retain explicit registration and allow out-of-layer results. The complete 48 views form the signed permutation group B3.

## Executed exact connector-side diagnostics

All 27 balanced triples, all 91 degree-12 exponent triples, and synthetic symmetric matrix [[4,2,-3],[2,9,1],[-3,1,6]] under simultaneous coordinate and matrix transport.

| views | unique | inverse matches | multinomial weight matches | quadratic matches | internal composition matches |
|---:|---:|---:|---:|---:|---:|
|3|3|81|273|81|9/9|
|6|6|162|546|162|36/36|
|12|12|324|1092|324|144/144|
|24|24|648|2184|648|384/576|
|48|48|1296|4368|1296|2304/2304|

Full B3 orbit sizes on balanced triples: 1,6,8,12, classified by number of nonzero coordinates. The origin is fixed. Quadratic covariance: (Tx)^T (T H T^T)(Tx)=x^T H x. This does not imply H commutes with T, or that a physical gauge field is invariant under T.

Historical Pi, anti-Pi, anti-anti-Pi, Brown center and Omega point remain source-recovery obligations. Cyclic views are candidate registrations only; no numerical value of Pi is inferred from their count. Test the historical forward/inverse closure after recovering the exact maps.

## Next acceptance gates
- Native Rust 1.81 integer-only implementation under existing native policy, strict Clippy and negative tests.
- Preserve signs of full polynomial monomials under substitution, test exact coefficients and orbit multiplicity.
- Apply only verified covariant transformations to actual transported Yang–Mills blocks; move all registered geometry, colours, orientation signs, reference links and multiplier shares together.
- Compare actual held-out entries with direct evaluation, count reconstruction cost including selectors, no reuse/acceleration claim until measured.
- Keep independent certificate verification and background-uniform positivity separate.

Related evidence: [CIPC143 Wilson workflow](https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/actions/runs/48647273064) (Wilson job passed 11664 plaquette entries and 4148640 projected entries; full residual fan-in remains pending at this writing). [CIPC144 ordered face PR](https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/pull/183).
