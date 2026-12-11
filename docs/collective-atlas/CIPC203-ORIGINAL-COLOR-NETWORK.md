# CIPC203 — Original weighted factor-network color execution

2026-12-11. Resume original P-NP network work. Original archive SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5, each of four manifest CNF hashes checked, local component ownership and registrations rederived using CIPC169 extractor. No archived executable executed. Separate NumPy integer replay.

FN063 supplies F(a,b,c)=a+H(b-a,c-a) modulo3. Relative colors 0,1,2 mean false,true,unknown. Define AND,OR,NOT by strong Kleene tables on relative colors. For a registered reference t, physical palette symbol is (relative+t) mod3. Apply each full rule with that reference, and subtract t to decode. NOT ignores its second data input. All gates at a given assignment share the same reference; no claim of invariance under independent shifts of individual input fields. Integer weights remain independent exact coefficients. Only complete Boolean assignments enter weighted summation.

All1179 original components from three w28 and one w48 network, eight registered variables each (two exterior,six interior). 301824 relative truth cells agree with original source bitmask evaluator. Four reference configurations (uniform0,1,2 and assignment-index modulo3) produce1207296 additional exact truth comparisons. All4716 ordinary boundary values agree with frozen CIPC170 tables, all4716 weighted values with independently summed source bitmask and fixed local weights (1+j mod3,2+(j+1)mod4). Counts SHA256 1238de27ad6661368618313bfa85db074ea4fe1c52ffb31d73c0e5b91238707c; weighted SHA256 18514d689b2bb78cced07a193696f589fb209e1efdd665fed062ffe8f93d8fdb (compact JSON ordered rows). No new complete w48 count.

Partial logic: first component of each original input, all3^8=6561 partial states each (26244 total). Compare full color execution under varying reference and separately enumerate all compatible Boolean completions. 13359 definite outputs valid,12885 unknown outputs;6545 unknown states have no satisfying completion. Strong Kleene unknown is not an existence witness. This is not a complete SAT decision procedure for partial assignments.

Matched exploratory local truth-table timings over all1179 components, three repetitions, same Python process, common extraction excluded. Bitmask ns10219416,9873589,10503286; relative palette lookup ns548766440,532287951,564138630. Medians10.219416ms and548.766440ms; color table path53.70x slower. The outputs have different storage formats (packed integer vs uint8 array), both contain identical truth information; timing includes their respective output construction, not a complete solver benchmark. Use existing fast bitmask/DAG machinery for truth-table generation; color rules provide an exact alternative interface, not demonstrated acceleration.

Native candidate adds cnf_color and color_boundary in collective_color_rule.rs, checked u128 weights, relative logic validation; four source fixtures in collective_boolean_dag.rs cross-check all3072 complete assignment/reference values,12 ordinary boundary tables and108 weighted tables, plus malformed, overflow and unknown controls. Commits b2b62ff6ca878402fd8e21ca89865e0e3d18d94a and7a9b67384fdac00c4fe739b1fb7ad60f28f07e97 passed both mandatory jobs in workflow [#48806934299](https://github.com/JesseBrown1980/P-NP/actions/runs/48806934299), run 699 (Rust 1.81 tests, strict Clippy, locked build and independent published-evidence verification). This gate covers the four native fixtures, not a native replay of all 1179 components. Previous FN063 full gate PASS run48804634428. Replay archive CIPC203-original-color-network-replay.zip SHA256 3f7596072bbd1a08951fd4bfca9bd2b492827001a3e55fff1e63236eb250ca01; SHA manifest and ZIP CRC passed. Requires original archive separately. No Python runtime added to repo.

Next: test whether exact compiled color-rule equivalence provides measurable reuse beyond existing Boolean DAG; avoid slower explicit truth enumeration; combine modular/cutset plans and advance checkpoint36 under explicit resource budget. Full independent w48 fan-in and general P=NP remain open. No absolute shtuka identification.


## 2026-12-11 source recovery and native full-corpus acceptance

The exact original network archive is now recovered from historical Actions artifact 16228962279 (run 48185277801), SHA-256 `4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5`. The earlier statement that the source archive was still required is superseded.

A separate direct source-to-view audit applies each registration's CIPC170 six-variable permutation/sign mask to the source-derived local truth table. All 1,179/1,179 transformed tables match the stored `truth_hex`; all 48 view IDs occur; zero mismatches. These 48 local six-variable views are not the same action as CIPC145's 48 B3 signed permutations on three geometric coordinates.

The new native test `native/src/cipc203_full_source.rs` reconstructs the four DIMACS inputs and all 1,179 components from the original archive. Rust 1.81 workflow [#48862818396](https://github.com/JesseBrown1980/P-NP/actions/runs/48862818396) passed the source-backed full-corpus test, zero-warning strict Clippy, and locked release build.

Native receipt:

```
CIPC203_NATIVE_SOURCE|components=1179|truth=301824|color=1207296|ordinary=4716|weighted=4716|partial=26244|bank_nodes=8794|registered_nodes=5577|PASS
```

The source-backed replay report is [CIPC203-SOURCE-BACKED-REPLAY-20261211.md](CIPC203-SOURCE-BACKED-REPLAY-20261211.md). This closes the local 1,179-component native replay gate. It does not claim a complete global w48 contraction, a standard P=NP proof, or a Brown B3-to-SAT witness decoder.
