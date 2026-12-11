# CIPC169 — Original-network Boolean function inheritance

Source-frozen research diagnostic, December 11, 2026. Original GitHub Actions artifact 16228962279 (run 48185277801), ZIP SHA-256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. Downloaded anew and matched the historical CIPC110 digest. Every original CNF SHA-256 matched the embedded MANIFEST.json. No downloaded executable was run.

| Source | Variables | Clauses | Boundary | Local components | CNF SHA-256 |
|---|---:|---:|---:|---:|---|
| w28 bank r0 | 1216 | 4356 | 28 | 198 | 82a0e1ae8a00ef5c4c4edeb83291fe7386d2fd9877adcc83cb8da69003527f89 |
| w28 unseen r1 | 1252 | 4789 | 28 | 204 | 71e9763fc234d221e771f0127e40c8f800775ef8af93416006a9d855e2e60d1e |
| w28 unseen r2 | 1258 | 4776 | 28 | 205 | 0552a26b43b19577cbe1e2bdedaf66c06ef7d206199c10957770754caf67f0de |
| w48 unseen r2 | 3480 | 13543 | 48 | 572 | 7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9 |

## Exact construction

Primal graph boundary degree >7. Remove those boundary vertices and independently find connected components. Every clause has a unique interior-component owner, all 1179 components have six interior variables and exactly two boundary variables. Register the two sorted boundary addresses then the six sorted interior addresses. Compile the 256-bit Boolean truth relation via literal masks and clause OR / CNF AND. Intern reduced ordered binary decision nodes (level, false child, true child), terminals zero/one. Identical children eliminate the decision. All nodes use the same eight-level positional registration. Function identity is the complete Boolean relation for that registration, not its unweighted count.

For a fixed boundary and local integer weights, evaluate by the recursive sum of weighted children, multiplying skipped local variables by the sum of their two weights. Per-call numeric memo only; the persistent bank retains no numeric counts. Independent literal-by-literal enumeration of each of the 256 assignments per component verifies all four unweighted and all four weighted boundary entries. Weighted vectors were (1,3),(2,4),(3,5),(1,2),(2,3),(3,4). All 301824 assignments were independently tested. 4716 ordinary and 4716 weighted comparisons pass, 9432 in total. The weighted comparison distinguishes functions beyond their ordinary counts.

| Network | Local nonterminal node occurrences | Occurrences already present in training bank | Unique reachable nodes | Newly interned nodes | Distinct roots |
|---|---:|---:|---:|---:|---:|
| w28 bank | 5742 | training | 2035 | 2035 | 197 |
| w28 unseen r1 | 4994 | 3101 | 1849 | 1545 | 204 |
| w28 unseen r2 | 4800 | 2861 | 1783 | 1385 | 204 |
| w48 unseen r2 | 15168 | 9066 | 4576 | 3829 | 569 |

First network only is the training bank, frozen for measuring inherited-node occurrences. No held-out complete root was present in the preexisting cumulative bank. 15028/24962 held-out node occurrences (60.2035%) match the first training bank. Across all four sources, one canonical shared bank uses 8794 nonterminal nodes vs 30704 occurrences in separate reduced component DAGs (71.3588% fewer node records); terminal and component-root references, registrations, allocator and mapping overhead excluded. This is not byte compression or runtime speedup. The truth relations were computed before interning, so this measures reuse of structure, not avoidance of local truth compilation.

## Original complete w28 count comparison

Using the DAG-derived boundary tables as factors, independently perform min-fill elimination with exact integer object arrays. All three original expected integers match the authenticated manifest.

| Network | Induced width | Sum of output table entries | Complete count |
|---|---:|---:|---|
| w28 bank |19|1896959|53358304249619017364226482624589921704825668220842388391224327999480385103192010629665107001502721039872819200000000000000000|
| w28 unseen r1 |18|1400319|43490810686860752354843810495481453735101650062180672155748815770934089039298315396339385357041664000|
| w28 unseen r2 |18|877567|89140564815516854279137761738669410896256712762036734850030799076493727565319159048403156992000000|

No full w48 contraction; no w48 slice coverage increase. Boundary complexity unchanged from the matched original topology. Prior original-network results with no robust runtime improvement remain valid.

Local diagnostic Python integer arithmetic / NumPy object arrays only, not new accepted executable repository code. Replay archive CIPC169-original-network-diagnostic.zip SHA-256 e74385a917d34c213a94f5e46023967f4ddc2fbbb8125d2ba82c0db34c98d7e5 supplied in conversation (scripts, log, metrics and checksum manifest); requires original ZIP and NumPy; no downloaded binaries. Native candidate module native/src/collective_boolean_dag.rs compiles arbitrary registered eight-variable clause components with checked u128 weighted PLAY and a bounded node bank. Four source component samples from the original four CNFs are transcribed with their exact original registration. Native acceptance covers those samples, 27 weight variations per sample and rejection controls, not the full original production corpus. New native workflow pending. Historical Pi solver formulas, full augmented Yang–Mills alternative assembly, general P=NP and an arbitrary-CNF complexity result remain open.
