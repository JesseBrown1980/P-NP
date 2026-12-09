# CIPC107 — higher-order differences and shared generative functions
2026-12-09. Synthetic exploratory only. Parent CIPC106 archive regenerated all SHA256SUMS; no external reviewer replay or native Rust acceptance. Original CIPC105 production inputs unavailable. No w28/w48 production promotion.

For each tile extract scalar gcd g, set D=Delta_i^p Delta_j^q(A/g), p,q in 1..3. Zero exterior extension. A_ij=g sum_{u<=i,v<=j} D_uv binom(i-u+p-1,p-1) binom(j-v+q-1,q-1). Test sparse gap encoding and arithmetic progression of equal nonzero values. Bank interns repeated identical atom payloads across tiles after normalization; compare 16/32/64/128 tile sides. Charge shape, bank count, tags, definitions, references, gcd and selector; executable excluded in both arms. Local atom selection bytes-first; outer separate bytes and multiplication objectives, not exhaustive arithmetic optimum.

| synthetic case | CIPC106 bytes incl selector | CIPC107 selected bytes | CIPC106 arithmetic mults | selected arithmetic mults |
|---|---:|---:|---:|---:|
| full rank prefix |391|22|256|256|
| repeated scaled tiles |37621|297|16512|5952|
| global polynomial |59098|25|16512|9|
| piecewise mixed |8499|8499|4547|4547|
| dense random |31709|31709|16512|16512|
| product plus noise |28558|28558|16512|16512|

98,304 distinct matrix cells, 48 new codec trials, 84 randomized controls. All tested reconstructions and separable and nonseparable weighted sums matched. Separate binomial decoder (no producer imports) verified all five new-family selected streams (three unique); seven parent selections not redecoded by that decoder. Parent replay verified all original streams. Repeated scaled case shares one bank atom across 64 tiles, best unshared 6344 bytes incl selector; full rank prefix XZ unchanged at 80 bytes. No lossless compression theorem or complexity result.

Adjoint repeated suffix sums evaluate separable contraction; arbitrary dense W uses repeated 2D suffix sums then sparse dot. Dense W preprocessing O((p+q)mn); producer validation materializes matrices. Multiplication count 2s+1 per tile excluding additions, bit cost, discovery and decoding. Entire producer elapsed 10.01s max RSS 119344 KiB in container, not a matched speed benchmark. No speedup demonstrated. Native Rust unavailable.

Archive CIPC107-shared-generative-functions.zip SHA256 468039b56f50ea8bcdea8299761a856605b3de6624bb560fa29fe7eb595ebc22 contains probe107.py, verify107.py, RESULTS.json, VERIFY.json, parent experiment, selected frozen streams, README, SHA256SUMS. Archive supplied in conversation, not committed here.

Next: recover authenticated CIPC105 production sources; source-coordinate partitions and matched CIPC104/105+XZ; amortize common atom contraction by accumulating transformed exterior weights across tiles; evaluate full source-factor contraction, time/RSS and Rust 1.81 independent acceptance. Preserve negative controls and original main policy.
