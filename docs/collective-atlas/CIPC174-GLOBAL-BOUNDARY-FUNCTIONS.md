# CIPC174 — Exact global boundary block functions

Resume original w28/w48 collective work after the separate Bitcoin diagnostic; no Bitcoin targets used. Original production archive SHA-256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. All four CNF hashes checked against original manifest. Independent local graph component extraction and literal evaluation of all 301824 assignments reproduced the 1179 local boundary factors (4716 table values, compared as multisets with CIPC170 registered tables). Original rank-one separation and min-fill ordering retained.

Each generated intermediate boundary tensor is flattened in sorted source-variable order. For a consecutive block r, freeze g=gcd(r) and primitive function p=r/g (zero block uses g=0,p=0). Intern equal p and retain the block's scalar and dictionary index. Test block lengths 8,9,27,64,81,243,512 where available, including partial final blocks. These are contiguous block lengths, not proved coordinate symmetries or 9/27/81/243-component groups. Compare every reconstructed coefficient against the dense exact integer tensor. Select smallest payload among the candidates and raw fixed-width storage. Serialize actual chosen representation and independently parse every entry again. Dense baseline CBR1 has 16-byte header and minimal uniform byte width per table. CBF1 has 32-byte header, fixed-width dictionary entries, two-byte row lengths, fixed-width scalar and reference per block. Same external scope metadata excluded on both sides. No allocator or peak RSS claim.

| Source | Elimination steps | Entries | Candidate round-trip checks | Fixed-width bytes | Selected packed bytes |
|---|---:|---:|---:|---:|---:|
| w28 bank |28|1896959|13277704|42974812|22399946|
| w28 unseen1 |28|341951|2391944|6745722|3877590|
| w28 unseen2 |28|765439|5357064|11195655|6278108|
| w48 unseen2 |3|409600|2867200|2031664|171344|
| Total |87|3413949|23893912|62947853|32726988|

All three w28 counts match original expected integers. All selected packed encodings were independently parsed and compared for another 3413949 coefficient checks. Combined 48.0094% payload reduction; w48 first three tensors alone 91.5663%. Chosen length frequency: 8:19, 27:7, 64:32, 81:10, 243:2, 512:8, raw:9, 9:0. Not an optimal encoding theorem. No new w48 slice coverage; next elimination (variable3059) has output width20, capped at19 for this diagnostic; remaining45 variables. Full w48 contraction is OPEN. Sum of serialized intermediate tables is not peak memory. Dense elimination was performed before dictionary construction; no global runtime or memory improvement claimed. This is an exact arbitrary-precision source-bound Python diagnostic, outside the native runtime.

Native module collective_boundary_functions.rs implements bounded u128 primitive function interning, random access and direct weighted sum with overflow rejection. Tests target 25488 synthetic coordinate comparisons and controls; it is not yet the arbitrary-precision packed codec or a full contraction solver. Source head 551bd882b035a48999ab8ce5b0e897655f4d7178. Native gate pending. Prior registration gate both jobs PASS run 48773988150.

Replay ZIP CIPC174-boundary-functions-replay.zip SHA-256 20fb12e978f327c066f324ba08da5cfc85befdb14b955c1ddf89e7c4cdabd747, 5 members with SHA manifest, ZIP CRC checked. Requires original production ZIP and NumPy. Next: compute directly on block functions without materializing dense tensors, test whether repeated weight patterns permit sharing weighted contractions, bounded streaming width20+ and nonlocal separators, regenerate collective certificate atlas. No general SAT complexity theorem, historical Pi recovery or continuum Yang–Mills claim.
