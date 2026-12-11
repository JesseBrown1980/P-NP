# CIPC185 — Exact cutset conditioning and bounded residue PLAY

2026-12-11. Resume original w48 collective work, not Bitcoin. Original production archive SHA-256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. Source CNF and rederived local factors checked by the prior authenticated extractor. Separate Python integer / NumPy object and uint64 diagnostic; native acceptance distinct.

For a conditional boundary generator, choose a subset C of interior variables. For every assignment c to C, restrict every original factor, separate factors whose endpoints are both fixed into an exact scalar weight, contract the remaining interior graph, and sum the weighted results. This partitions the original interior assignments disjointly and exhaustively. Greedy cut selection minimizes remaining min-fill width then summed output cells, with deterministic vertex tie breaking. Independent reference uses min-degree ordering and reversed tensor axis registration, and evaluates original unmerged factors. At steps32 and34 the two cut orders are permutations of the same cut set, not independent separator families. Branch digests differ when branch order differs; final exact sums agree. No claim of globally optimal separators.

| w48 checkpoint | Original inner width | Cut bits | Branches | New inner width | Original cells | Total split cells |
|---:|---:|---:|---:|---:|---:|---:|
|30|18|2|4|16|771455|773244|
|32|20|4|16|16|3031679|3055728|
|34|22|6|64|16|12039423|12190144|

One deterministic exterior address per checkpoint, respectively 191747,60675,11523. All 84 branches per method evaluated; all three final exact sums match, with checkpoint30 additionally matched to the unsliced original conditional generator. These are selected conditional queries, not completed global eliminations. At checkpoint34, maximum output-table cardinality decreases by 64x, while total output-cell count rises by about1.25%. Not a measured 64x RSS reduction, not a speedup claim. Single-run producer ns225551375,558798768,2128495621; independently ordered verifier ns664150862,2372595997,9973001346. Peak process RSS KiB193052,120456,124772 respectively, inclusive of the diagnostic and step30 unsliced check. Planning costs ns446368820,1105933598,2025449761, separately measured. Full width36 w48 count remains open. Explicit diagnostic cap16 output width,12 cut bits,16 million total output cells.

Independent bounded uint64 residue execution recomputes each selected value modulo each of three moduli; all9 comparisons match the corresponding arbitrary-precision exact result. Product reduced at every multiplication; sum of two residues fits uint64 for the chosen moduli.

| Checkpoint | mod65521 | mod65519 | mod4294967291 |
|---:|---:|---:|---:|
|30|40440|35914|779327639|
|32|22136|13679|651188712|
|34|55503|25954|3999514270|

Three residues do not suffice to reconstruct these exact integers; no CRT recovery claimed. Next derive a certified magnitude bound and select sufficient pairwise-coprime lanes plus independent witness residues.

Native candidate native/src/collective_conditional_boundary.rs adds CutsetPlan, checked u128 exact mode, modular mode with validated modulus in 2..=u32::MAX, source-factor ownership separation, width16/cut12/16-million-cell caps. Original width26 fixture in collective_separable_boundary.rs adds 729 exact cutset checks and three residue comparisons per input, plus generated tests and overflow/refusal controls. Source commits fdaac7caba416dc88eff3b649a17731a56c405fd and 887a9a99b89ec332735c819ea531a81c7f84f82e; native acceptance pending. Large original checkpoint34 exact values exceed u128, so no claim of native exact production replay.

Replay ZIP CIPC185-cutset-residue-replay.zip SHA256 db567bd1d409985589146acf3c0262c39cf1a0f845027539ca93a0f903c0fad0, 11 SHA-verified members plus manifest; ZIP CRC PASS. Requires original production archive separately. No Python executable added to native repo. No new independent w48 complete slice/fan-in coverage, general complexity theorem or continuum Yang–Mills claim.
