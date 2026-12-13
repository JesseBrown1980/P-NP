# CIPC218 — full-source crossing-mode budget and identical-form merging

Uses the source-authenticated w48 incidence network and CIPC217 packet census. Independent integer reference reconstructed the graph from the original CNF and evaluated the uncancelled rational Cauchy packet formula modulo 2^p. Native candidate independently uses the accepted dyadic packet arithmetic. For group counts 32 and 64, one/two label coordinates, active t=1 (and t=2 for L=4), z=1, precisions 8,16,32, test 18 configurations and 20,100 original crossing entries.

If two mode variables have exactly the same source form L_Z(X), combine their target coefficients before expanding the row product. This follows by distributivity, with no probabilistic collision or quotient approximation. In length-four odd-node packets, each tile has j=0,1; all positive powers j^b are identical, and even the b=0 form can coincide when only j=1 is present. Drop zero target vectors and use the minimum valuation of nonzero entries in each resulting target coefficient vector as its weight. The merged expansion must reproduce every original crossing matrix entry exactly.

For each mode with weight w and at most d target rows, its exponent cannot exceed d (each row selector is affine). The truncated product of (1+x^w+...+x^(dw)), retaining degrees <p, counts a conservative candidate monomial budget. Coefficient cancellations, mutual exclusion of modes targeting the same row, and further dependencies can reduce actual support; these are not measured contractions. Compare published weight b+1 on the surviving modes, actual minimum valuations, and exact merged forms. The native implementation saturates only when the u128 count cannot be represented; all sharp and merged reference budgets in the test fit u128. No use of floating point.

| Groups | L | t | p | Original modes | Merged modes | Valuation-only budget | Merged budget |
|---:|---:|---:|---:|---:|---:|---:|---:|
|32|4|1|8|3025|1104|1138160|609961|
|32|4|1|16|6873|1104|13976198987742|13422420131184|
|32|4|1|32|14569|1104|4346172556381159007393281|718055008789787989860477|
|64|4|1|8|4033|1123|1447884|631128|
|64|4|1|16|9857|1123|15777340536820|14687296710492|
|64|4|1|32|21505|1123|8087922795431565079540876|852171763067826649926159|

All six odd-node L=4 cases improve the candidate budget. At 64 groups, p=32, formal mode count falls 21,505 to 1,123, but the merged candidate count is still about 8.52e23. At t=2, 64 groups, p=32, the bound is 4299502844744977176361545130095108. These are low-precision structural measurements, not complete exact-count precision or Hermite child budgets. They explain why child-size reduction alone is insufficient: practical execution needs stronger structural factoring, shared-mode elimination, or a different contraction schedule. The paper's asymptotic assumptions are not asserted. CIPC218 independent native gate #49129813819 PASS (83 native workflow steps and four integrity checks). Integrated gate with CIPC220/221 still required because competing squash merges changed main.
