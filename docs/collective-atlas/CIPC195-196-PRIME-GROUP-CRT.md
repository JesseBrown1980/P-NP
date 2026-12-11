# CIPC195–196 — Ordered prime groups and hierarchical CRT

2026-12-11. Exact integer replay of previously calculated CIPC188–191 original w48 receipts; no new source contractions.

For ordered distinct primes p_0<...<p_(k-1), retain the ordered positive adjacent gaps d_i and endpoint radical R=rad(p_0 D p_(k-1)), D=sum_i d_i. Apply FN056 to the endpoint pair using (D,R), then accumulate the registered gaps to recover every interior prime. Validate order, primality, span and bounds. This elementary identity needs no abc conjecture. The gaps and radical are complementary information, not a claim of compression. Endpoints and endpoint radical alone do not identify interiors: (11,13,19) and (11,17,19) share D=8 and R=418.

| Group length | Tested windows | Distinct gap vectors | Distinct full registrations |
|---:|---:|---:|---:|
|3|9998|345|9998|
|6|9995|7911|9995|
|9|9992|9952|9992|
|12|9989|9986|9989|
|24|9977|9977|9977|
|48|9953|9953|9953|

All59904 overlapping windows among the first10000 primes recovered exactly. Absence of observed gap-vector collisions at24 and48 is finite-sample evidence only, not a uniqueness theorem. Native bounded prime-group candidate (2..48 primes) extends collective_prime_registration.rs, source ec96f449acb68a0318a4d7eebf2eef7f089d3d8e; tests all applicable group windows of the original36-prime lane set, plus ambiguous endpoints and invalid gap controls.

CRT composition: for coprime positive moduli m,n and canonical residues x,y, merge (m,x),(n,y) into (mn, x+m*((y-x)*m^(-1) mod n)). This represents the same pair of congruences. Composition is associative and commutative as a canonical residue/modulus pair for pairwise coprime leaves. Retain every lane/residue association. Independent Python integer replay of all six frozen original/tight-bound receipts at checkpoints30,32,34; 181 lane occurrences. Recover all six ordered prime groups; reconstruct under tree arities2,3,6,9,12,24,48 in both forward and reversed paired lane order:84/84 exact results, product>certified bound and separate witness checks, original scale restored. 181/181 single-lane +1 perturbations rejected by bound or witness. No new witness contractions; use frozen witness receipts. At arity3 the largest original36-lane receipt uses four tree levels and35 binary merges. No reduction in source lane count or measured runtime. All trees have n-1 binary merges.

Native reconstruct_grouped candidate in collective_wide_crt.rs uses bundles of1..3 u32 lanes (<2^96 modulus), bounded u128 modular arithmetic and 2048-bit wide Nat operations. For six receipt lane lengths 33,25,34,26,36,27, bundling by3 would use62 wide bundle updates instead of181 single-lane updates; local bundle work still required, not an operation count or speedup claim. Tests target three original long fixtures, forward/reversed lane ordering and malformed, insufficient-product and mutation controls. Native source 1e03145c3ae96df1d67d6a6c70d59119942e35cd; acceptance pending.

Replay ZIP CIPC195-196-prime-group-crt-replay.zip SHA256 99ce1b264a44c135191f00867c9362ff01a8f68ea353b3eb56f0432b60301160; ten member hashes and ZIP CRC verified. Contains independent Python script, six frozen receipt JSONs and results. Neither an implementation of the unpublished candidate absolute shtuka nor a proof of abc or general P=NP. No new w48 conditional values; checkpoint36 remains above previous resource cap. Next: native gate, bound and memory-aware partition planning, compare grouped reconstruction costs, advance source contractions and update atlas.
