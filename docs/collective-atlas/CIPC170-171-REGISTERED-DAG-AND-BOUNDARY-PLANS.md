# CIPC170–171 — registered decision functions and global boundary controls

2026-12-11. Authenticated original production ZIP 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5; each CNF checked against manifest. Exact local Python diagnostic outside the native Rust acceptance runtime. Prior CIPC169 source-identity record unchanged.

Each local component retains both external boundary positions. Candidate set: six cyclic rotations of the six internal variables, each with ordinary and reversed order, times four polarity masks 0,21,42,63. Exactly 48 candidates per component; these are selected registrations, not the complete signed permutation group or recovered Pi. Transform full 256-bit Boolean relation using a bijective bit-address mapping. Compute reduced structural node tuples. Minimize lexicographic (new nodes relative to current bank, reachable local nodes, candidate id), commit selected nodes only. Input weights permute and swap with the coordinate signs. All selected registered truth tables compared to literal-by-literal source evaluation via separately reconstructed coordinates (301824 pointwise checks); all 4716 ordinary and 4716 weighted boundary counts independently reproduced. The metadata must remain with each root; six bits suffice for the candidate id but not for the full original source registration.

| Source | Candidates | New shared nodes | Selected node occurrences | First-bank inherited occurrences | Nonidentity views | Cumulative bank |
|---|---:|---:|---:|---:|---:|---:|
| w28 bank |9504|1260|5193|training|190|1260|
| w28 unseen1 |9792|1081|4617|2963|200|2341|
| w28 unseen2 |9840|921|4457|2771|200|3262|
| w48 unseen2 |27456|2315|14587|9102|554|5577|

56592 candidates, 1144 nonidentity registrations, 14836/23661=62.7023% held-out node occurrences inherited from the first bank. 5577 shared nodes vs original fixed-register bank8794 (36.5818% fewer), vs separate fixed-register nodes30704 (81.8362% fewer). Selection uses a growing bank and is not a global optimality certificate; candidate enumeration costs extra computation. These are node-count reductions, not measured storage or runtime reductions. Native module collective_boolean_dag.rs adds compile_registered and play_registered, scratch scoring and checked weight transport, with four original source samples and 27 weight variants per sample. Native full-corpus replay remains outstanding.

## CIPC171 — global contraction control

The exact registered boundary tables feed the original factor network. Separate rank-one positive 2x2 factors by integer GCD and verify all four reconstructed entries. Enumerate 96 plans per network: min-fill or min-degree score and 48 deterministic tie orders (SHA-256 seeded ordering, seed0 original numeric order). Score sum of 2^output scope, then width. None improves the baseline min-fill plan. All three complete original w28 counts independently recomputed with exact integer arrays and match source manifest.

| Source | Rank-one factors separated | Baseline/selected width | Baseline/selected output entries |
|---|---:|---:|---:|
| w28 bank |0|19/19|1896959/1896959|
| w28 unseen1 |40|17/17|341951/341951|
| w28 unseen2 |16|18/18|765439/765439|
| w48 unseen2 |0|36/36|159273861119/159273861119|

384 tested plans; no full w48 contraction attempted. The w48 primary sum and prior independent coverage remain unchanged. The earlier rank-one reductions are reproduced, not newly discovered. Local mathematical inheritance has not solved the global width bottleneck. Next investigate nonlocal separators and reusable exact boundary tensors under an explicit resource cap; compare full planning and construction costs to existing algorithms.

Replay ZIP CIPC170-171-registration-replay.zip SHA-256 573a515fe561b94de61c6ba4de5a592780e4045bdffd0c1be86b6c30c38d9f57; seven members, checksum manifest and ZIP integrity checked. Requires original production ZIP, Python and NumPy for independent diagnostic. No new Python executable added to repository. CIPC169 prior full native gate completed both jobs PASS in run 48773179955. CIPC170 new native source commit bce5aee1c2d8460bb939224113d1468654b3d60f; new gate pending. Historical Pi formulas, original global w48 replay, combined alternative Yang–Mills assembly and general complexity proof remain open.
