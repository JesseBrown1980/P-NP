# CIPC34 — shared NP/BQP ternary character reduction
Protocol 292bb23f001882c61f3fd3f59d6af3f6867eafc8. Parent CIPC33 manifest verified, ZIP SHA 2faf02cf8b7b941b5eec491c5f08fab190a2dfdc1fb21c86df1749bfd6f5107e. Unchanged parent solve/Gauss/butterfly engine. Seed 340043046721. 16 ternary variables, affine ranks 4/8/12, four constructed fixtures per rank. After affine substitution original polynomials exactly reduce to designed forms. Character orthogonality gives N_s=3^-m sum_lambda w^(-lambda.s) sum_x w^(lambda.f(x)). Quadratic inner sum via inherited GF3 Gauss elimination. Disjoint variable/constraint components factor; unused variables contribute powers of three. Exact syndrome measurement law of a reversible syndrome oracle on uniform affine input is N_s/3^d, d=16-rank. This is mathematical distribution calculation, not execution of full ancilla circuit, not a BQP simulator. 
All 4410 syndrome counts match direct enumeration of original quadratic constraints on affine solutions, plus 4410 complex character sums independently reconstructed from count histograms. Rank4 single fixture independently sweeps all 43046721 original assignments, 531441 affine hits, 176904 solutions, 7845981756ns. Nine SAT witnesses recovered without planted answers by count-only self-reduction (105 conditional count calls, 22716 character sums); all original constraints checked. Three contradictory normalized polynomial pairs rejected before character sums in count-only mode. Full distribution mode includes their distributions.
rank | family | solutions | character sums | affine prep+distribution ns | direct affine enumeration ns
4 | single |176904|3|1086887|274042568
4 | split |968|27|2628517|807475060
4 | coupled |741|729|153166511|786791651
4 | contradiction |0|9|1805628|346691612
8 | single |2187|3|826013|2493834
8 | split |18|27|1997037|9019829
8 | coupled |11|729|101624866|9045638
8 | contradiction |0|9|1568971|3702224
12 | single |24|3|597760|54772
12 | split |8|24|1391384|205389
12 | coupled |1|729|52216102|212650
12 | contradiction |0|9|962759|107282
Single local timings, original polynomial enumeration excludes affine prep; no optimized solver or stabilizer baseline. Count speed does not include witness recovery. Six split constraints require <=27 Gauss sums instead of729, but full syndrome output still729 entries. Count-only avoids full distribution output. Coupled m constraints retain exponential 3^m sum, and rare satisfying probability can be exponentially small. No general polynomial-time guarantee. Complete 12 JSON certificates total63466 bytes, includes original and reduced systems, counts and component metadata. 
Archive [Drive](https://drive.google.com/file/d/19M1yg_ndWTfJdWaNSVwHDICh32JTdcvZ/view) SHA256 26ac9899674d7de5be6577fe0d82d7727faca031091f858c8f96ef2b2df0b5a5. ZIP CRC and manifest passed. Executable source and audits included. Native Rust unavailable, 21M training unchanged, no mining. Next: sparse separator conditioning, rank-aware routing between counting and enumeration, independent scaling with bounded and growing separators, standard NP and stabilizer/near-Clifford baselines, full resource and certificate costs. No P=NP or P=BQP proof or background execution.