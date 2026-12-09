# CIPC108 — grouped function-bank contraction
2026-12-09. Synthetic exploratory only. Parent CIPC107 SHA256SUMS verified. Original w28/w48 frozen inputs not recovered; no Rust 1.81/native certification, external review, or production CRT promotion.

For each distinct atom F, build coefficient grid G, zero where other atoms occupy the position. Factor exactly G=sum_l a_l b_l^T. Then A=sum_F G⊗F and x^T A y=sum_F sum_l (sum_r a_l[r] X_r)^T F (sum_c b_l[c] Y_c). Use higher-difference adjoint suffix sums and sparse dot on F. Two-term additive factorization when valid, otherwise row/column support expansion; every grid entry verified. Not a minimum rank certificate.

Frozen repeated-scale 128x128 matrix: 64 references, one atom, 46 nonzero differences, two factors. Four arms:
| arm | multiplications | additions | median ns |
|---|---:|---:|---:|
| dense row-dot |16512|16512|2449268|
| separate replay |5952|5888|932237|
| cached replay |5952|3368|755115|
| grouped |408|950|116693|

Nine warm evaluations per arm, same Python arithmetic instrumentation, parsing and discovery excluded, plan generation separately 37426 ns. Unit scale multiplication skipped in grouped aggregation, not elsewhere. No peak RSS measurement, no end-to-end or native speedup established. Counts exclude integer bit cost and other nonarithmetic overhead. All outputs agree exactly.

Random-scale same-atom case: 8 factors, grouped 1728 mult +1760 add vs separate 5952+5888. Global polynomial negative control: separate 9+767 vs grouped 136+895. General dense exterior W negative control on repeated-scale case: dense 16384 mult+16384 add, separate 3008+49088, grouped 16174+17151; dense fastest. Arbitrary W input has mn entries; do not infer general elimination benefit from separable bilinear probe.

Four complete synthetic 128x128 cases and 84 randomized signed, zero and mixed-atom controls passed exact bilinear and arbitrary-weight contractions. Separate binomial verifier (no producer imports) confirms coefficient grids and source hashes, reconstructs 65536 entries and checks 36 fresh bilinear challenges. Four mutated plans rejected (changed coefficient, source SHA, omitted factor, atom SHA). This is locally separate verification, not an external audit.

Archive CIPC108-grouped-computation.zip SHA256 83486c02af3ac0d49d812998c6bde4830af2b8e1876e4b5c100f560179fddb34 contains producer, freeze/verify scripts, parent sources, results, PLAN.json (5506-byte audit certificate), VERIFY.json and SHA256SUMS. Plan is not a compressed codec; charge transmitted certificate or regeneration cost. Replay: python probe108.py; python freeze108.py; python verify108.py. Timing naturally varies. Archive provided in conversation, not committed here.

Next: cost-aware evaluator selection, recursive coefficient-grid factorization including integer rank-one and higher-order differences, source-derived factorized exterior weights (not assuming separability), full cost including freeze/search/plan, authenticated w28/w48 sources, Rust 1.81 and independent CRT. No absolute floor or P=NP claim.
