# CIPC106 — adaptive mixed-difference representation
2026-12-09. Synthetic exploratory PASS only; native Rust 1.81 and independent reviewer replay NOT_RUN. Original CIPC105 frozen data unavailable in this session. No w28/w48 production promotion.

For zero boundary values define D_ij=A_ij-A_(i-1,j)-A_(i,j-1)+A_(i-1,j-1). Then A_ij=sum_(u<=i,v<=j) D_uv, and x^T A y=sum_uv D_uv (sum_(i>=u) x_i)(sum_(j>=v) y_j). In the planted full-rank example A_ij=1+min(i,j), A=L L^T with L unit lower triangular, so det(A)=1; D is identity. Sparse replay uses 2s integer multiplications for s nonzero differences, versus mn+m for the matched dense row-dot baseline. Additions, bit costs, search and decoding excluded from that count.

Adaptive dynamic programming over midpoint horizontal and vertical partitions (down to 8-wide leaves, odd lengths allowed) compares raw signed varints, sparse gap-coded differences, constants, exact additive and integer rank-one leaves. Separate byte-first and multiplication-first objectives; other metric tie-break. All shape/tag/partition and coefficient bytes counted. XZ preset 1 post-hoc only. Integer-only Python with arbitrary precision.

| Synthetic 128x128 case | Raw bytes | Adaptive byte-first | Raw multiplications | Arithmetic-first multiplications |
|---|---:|---:|---:|---:|
| Full rank prefix |20614|390|16512|256|
| Mixed piecewise |31142|8498|16512|4547|
| Dense random |31708|31708|16512|16512|
| Product plus noise |35295|28557|16512|16512|

Byte-first noisy case requires 28550 multiplications, 72.90% more than raw; arithmetic selector rejects this transform. Mixed case whole-block byte-first uses 20876 bytes and 16888 multiplications. All 65536 distinct planted/control entries reconstructed exactly in four arms, three weighted contractions each; 84 extra randomized controls in two objectives passed. Replay streams raw/difference entries without dense matrix materialization; only separable external weights tested. No peak RSS or runtime measurements. No absolute representation floor or complexity claim.

Conversation archive CIPC106-adaptive-difference-probe.zip SHA256 1924e50edb786aa0de00f95b5057590dba02a372edb3b072701f0f15200ecea8 includes probe.py, README, RESULTS.json, all 16 frozen encoded streams and SHA256SUMS. Run python3 probe.py to regenerate. Archive not uploaded to GitHub; this is a record only.

Next: authenticate original CIPC105 inputs, compare to axis-content/recursive and XZ baselines, combine mixed differences with branch content, test nonseparable environments and source-derived partitions, record measured time and RSS, port to Rust 1.81 and obtain independent replay before production promotion.
