# CIPC192–194 — Primitive modular messages and prime registration

2026-12-11. Original w48 source archive SHA-256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5. Separate Python exact integer and NumPy uint64 diagnostics; no complete w48 count.

## FN055 candidate: primitive modular message inheritance

For each cutset assignment extract the gcd of each unary interior factor; transport the product of these scalars with the fixed-factor weight to the final branch contribution. Key each intermediate message by plan step and the ordered primitive unary pairs on which it depends. Moduli and original internal factors remain fixed across a sweep. The entire normalized patterns remain distinct across all 84 branch assignments at checkpoints30,32,34. LRU under a 262144 residue-slot cap gave no hits. Planned frequency-based admission of repeated projected primitive keys under the same cap gave5,53,246 hits respectively, no eviction. At checkpoint34 normalization increases repeated occurrences from294 to324. The 84 original cut branches are all evaluated. No final output caching.

|Checkpoint|Baseline output cells (not multiplied by lane count)|Planned cells|Hits|Cached residue slots|Baseline median ns|Planned median ns|
|---:|---:|---:|---:|---:|---:|---:|
|30|773244|771452|5|10240|163986771|137733340|
|32|3055728|3019376|53|233472|482172889|482805185|
|34|12190144|12020400|246|259968|1783326408|1734169712.5|

240 residue comparisons match prior exact receipts (three checkpoints x eight lanes x two repeats x three initial methods, plus two repeats x two planned comparison methods). Total cells 16019116 to15811228, 1.30% fewer; 304 hits per sweep. Timing includes planned admission, excludes common source/plan setup and reference comparison; only two repetitions, no robust general speedup. Checkpoint36 proposed cut of eight bits produces256 branches of width16, 47974144 total cells; HOLD at existing16-million-cell cap. No checkpoint36 value calculated. Python diagnostic only, native normalized-message bank not yet submitted.

## FN056 candidate: prime-gap and radical registration

For distinct ordered primes p<q, set d=q-p. The coprime abc triple (p,d,q) has R=rad(pdq)=pq rad(d), since neither prime divides d. Thus p=(sqrt(d*d+4R/rad(d))-d)/2 and q=p+d. Exact integer square root and primality validation recover the original ordered pair. This elementary identity does not require the abc conjecture. R supplies additional information equivalent to the pair product when d is known; it is not obtained from gaps alone and no efficient general factoring, compression or cryptographic result is implied.

Independent bounded Python check: first 10000 primes by sieve, 9999 adjacent pairs, 34 distinct gap sizes, 9999 distinct (gap,R) registrations and recoveries. Actual original 36-prime CRT set, sorted: 35 adjacent pairs, 21 gap sizes, 35 distinct registrations/recoveries. Repeated gap 2: pairs17,19 and41,43 have radicals646 and3526. Radical-only collision (1,8,9) and (1,3,4), both radical6. No uniqueness for general abc triples or arbitrary prime-group gap vectors.

Native candidate collective_prime_registration.rs, u32 prime identities and checked u128 radical/discriminant arithmetic, integer square root and trial division. Source commit f84c0065281b100e5bcdb267139680e6521a5ec2; module registration 9290b60efab850b707061166e02f636df743cd4c. Native acceptance pending. FN053 full acceptance passed run48790257068. FN054 still diagnostic-only.

Research motivation: the reported 7 December 2026 Alpöge announcement includes a candidate notion of absolute shtuki and statements of conjectures, not published proofs or that proposed definition. See https://www.math.uwaterloo.ca/~mrubinst/alpoge_41_statements/forty-one-statements-detective.pdf and https://www.datacamp.com/blog/abc-and-vojta-conjectures-claudes-new-proof-claims . No implementation or verification of the unpublished object and no identification of our finite generators with it. The prime-pair identity above is independently established elementary arithmetic.

Replay ZIP CIPC192-194-primitive-prime-replay.zip SHA256 b104a0b85470246b6608fb47c2a1d8e089202fd6cc17456804de9f0c00216e52, 34 member SHA checks plus manifest and ZIP CRC PASS. Requires original archive separately. Next: reduce generator width with alternative partitioning, compare finite normalized generators with stronger baselines, test exact registrations on larger known prime groups. Full w48 independent fan-in and general P=NP remain open.
