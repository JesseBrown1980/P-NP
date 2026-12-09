# CIPC109 — recursive coefficient laws and signed state coalescence
2026-12-09. Exploratory integer-only Python. Parent CIPC108 SHA256SUMS checked, separate verifier rerun PASS (4 plans, 65536 cells, 36 challenges, four negative controls). Five synthetic 128x128 matrices (two frozen), 84 randomized controls; exact agreement. No original w28/w48 sources tested, no Rust 1.81 acceptance or external audit.

For A=sum G⊗F and supplied W=sum B⊗H, <A,W>=sum <G,B><F,H>. Apply integer mixed differences of orders 1..3 to G and F with repeated suffix adjoints over both block and within-block dimensions; compare against CIPC108 grouped, cached, dense and exact integer rank-one alternatives. Choose by combined additions and multiplications, retrospective not a production cost oracle. Selected multiplication counts (CIPC108 -> CIPC109): frozen repeated 408->279; frozen random 1728->1728; prefix 1520->744; rank-one 1744->93; polynomial 424->424. Five grid difference certificates pass independent binomial reconstruction; corrupt grid rejected. Structured three-term exterior weights: repeated matrix 16384->150 multiplications and 16384->2982 additions; warm medians 2473496->323278 ns. Discovery 297330 ns separately, not included in evaluation; W supplied factored, arbitrary W not claimed. Whole producer peak RSS 98572 KiB, not matched per-arm memory. No native or general speed claim.

## Source-derived CNF and signed state coalescence
Generate 16-variable CNF with 10 clauses within each 8-variable partition and k crossing clauses of two literals per side. Crossing clause = 1-u(x)v(y) (Boolean falsification conditions). Use 256-bit support masks for each side. Initialize one pair (a,b,+1) from local clauses. For each crossing clause retain each signed pair and subtract (a&u,b&v,c); merge equal support pairs, discard empty supports and zero coefficients. Induction: state sum of rectangle indicators is exactly product of processed clause indicators. Final #SAT=sum c popcount(a)popcount(b). Inclusion-exclusion with exact state merging, not a general polynomial bound.

|Cross clauses|Formal expansion terms|Final and peak states|Exact #SAT|
|---:|---:|---:|---:|
|0|1|1|3796|
|2|4|3|4293|
|4|16|7|3317|
|8|256|20|3708|
|12|4096|45|2613|
|16|65536|172|951|
|20|1048576|172|1278|
|24|16777216|260|662|

Different generated instances, not a growing single instance. Formal expansion counts not executed baseline. All eight matched full truth-table bitsets. Separate verifier builds clause truth tables directly and verifies signed rectangle expansion pointwise on 524288 assignments via carry-free packed integer lanes, rejects coefficient mutation. Four smaller cases also match brute enumeration and separate subset bitset recurrence; corrupt term rejected. Largest case coalescence single-shot 768823 ns including setup vs full truth-table bitset 2479653 ns including setup; no comparison to optimized #SAT solvers. Worst-case state count may grow exponentially.

Conversation archive CIPC109-recursive-collective-computation.zip SHA256 9bb8df7f8cab8d059e1349d9d15e30f17b941c6b45ee5256735bcea629db6d0f contains source, frozen parent data, GRID-PLAN.json, RESULTS.json, VERIFY.json, COALESCENCE.json, COALESCENCE-VERIFY.json, README and SHA256SUMS. Replay python probe109.py; python freeze109.py; python verify109.py; python shadow109.py; python verify_shadow109.py. Archive not committed here.

Next: authenticate original w28/w48 sources; partition actual crossing hypergraph; compare state coalescence with exact elimination, caching and BDD baselines; measure full time/memory and native Rust 1.81, independent CRT. No absolute floor or P=NP claim.
