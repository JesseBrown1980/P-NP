# CIPC146 — recover historical pyramid ladder, test geometric and arithmetic registrations

Historical evidence: Combined Book of Laws-6(1).md, lines 1441–1448 (voice-00.md:825, Turn 0031), 1475–1477 (voice-00.md:875, Turn 0037), and line 455 (operator 2026-07-19T14:24:23Z). The records describe three prime colours and opposite colours, 6/12/24/48 pyramid passes (48 projected limit), inward-pointing antipolar triangular pyramids and finer spherical pie sectors. The antigradiated spherical pie extension is explicitly described as named, never run in this archived edition. Exact historical Pi/Anti-Pi/Anti-Anti-Pi solver formulas and original implementation of the sector refinement are not yet recovered.

Original executable law: [pascal_pyramid.py](https://github.com/JesseBrown1980/The-matrix-law-essentials/blob/main/python/matrix_tricks/laws_20261106/pascal_pyramid.py), Git blob a43ba88e2720a675e9337520c8c206cdd5e76a3c. It computes trinomial counts folded by exponent mod 3 on the 27-cube; the original jump law is separate and conditional on fixed linear evolution.

## New candidate exact geometry, consistent with source description

On cube [-1,1]^3, six square face pyramids have common apex 0. Split each square along one diagonal to get 12 tetrahedra, split along face-center to opposite vertices to get 24, then bisect each outer face edge to get 48. The 48 tetrahedra have a canonical representative with vertices 0, (1,0,0), (1,1,0), (1,1,1). Its signed permutation orbit has exactly 48 distinct tetrahedra. The group acts on all 48 chambers (2304/2304 membership tests). In scaled integer coordinates [-2,2]^3 each layer has total absolute determinant 384 (volume 64 scaled, 8 unscaled); per chamber determinants for 12,24,48 are 32,16,8 respectively. The 12- and 24-sector subdivisions are not the same thing as a 12- or 24-element chosen transformation subset. No spherical equal-area claim or physical symmetry is inferred.

## Actual Pascal law generalization diagnostic

Compute original trinomial weights folded mod 3, with candidate step weights (1,1,1), (1,1,-1), (1,-1,-1). These are experiment weights, not historical Pi definitions. Independently evolve the 27-state integer dynamic program with the three increments transported by each signed permutation. Compare registered states against folded multinomial formula at lengths 3,6,9,12,24,48. All 23,328 state comparisons match (6 lengths x 3 weights x 48 views x 27 states). Omitting the index registration produces 8,816 mismatches. Unsigned length 48 total count = 79766443076872509863361 = 3^48; nine reachable endpoint states. Tests used exact connector-side integer arithmetic; native Rust acceptance remains open.

## Scope

This identifies a mathematical bridge from original Pascal path counting to an exact spatial chamber subdivision and signed view covariance. It does not identify Pi solver formulas, invert arbitrary path aggregation, imply gauge-field symmetry or prove an improvement in complexity. In particular 3^48 paths may share nine endpoints, but a path cannot be recovered from its endpoint count. Next recover original solvers, implement Rust 1.81 with strict Clippy, and test signed registration on actual gauge-field geometry before claiming inherited physical calculations.

Related: CIPC144 face-Hessian PR #183. CIPC143 complete projected Wilson interval comparison passed; independent projected face correction remains open.
