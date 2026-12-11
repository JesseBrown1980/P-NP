# CIPC197 — Prime-gap recurrence and finite-range registration threshold

2026-12-11. Research question: does a sufficiently long ordered prime-gap pattern identify its absolute location? Distinguish finite-domain injectivity from universal injectivity.

## Published result

Banks, Freiberg and Turnage-Butterbaugh, Consecutive primes in tuples, Acta Arithmetica 167 (2015), 261–266, Theorem 1, DOI 10.4064/aa167-3-4, https://arxiv.org/abs/1311.7003 . For every m>=2 choose a sufficiently large admissible tuple of distinct shifts and g=1. Their theorem yields a fixed m-element subset h_1<...<h_m such that n+h_1,...,n+h_m are consecutive primes for infinitely many n. Hence at least one ordered gap vector of length m-1 recurs infinitely often, for EVERY fixed group size m. The assertion of universal unique distance patterns is false, including at m=24 and m=48. This does not assert that every admissible pattern recurs. Related: Lemke Oliver and Soundararajan, Unexpected biases in the distribution of consecutive primes (2016), https://pmc.ncbi.nlm.nih.gov/articles/PMC4978288/ , studies residue-class pattern frequencies, not identical absolute gap vectors.

## New finite test

Two independently implemented sieves (NumPy full sieve and Python bytearray odd-only sieve) enumerate the first 1,000,000 primes, last 15,485,863. Identical SHA256 of little-endian u32 list: a68d15e36520d9195b2b10c941fd9c8215b608d9ab75ba4e3d0d7c4413fc1f07. Gap array u16 LE SHA256 293ebb3cfced7eb5013ae44a026465a49c934124de16577c256e546cdb8b774d. Exact complete ordered gap vectors compared via NumPy fixed-size byte records; independent threshold replay via Python exact byte keys, not hash-only comparisons.

| Primes per window | Windows | Distinct gap patterns | Duplicate occurrences (windows minus distinct) |
|---:|---:|---:|---:|
|2|999999|78|999921|
|3|999998|1885|998113|
|6|999995|416737|583258|
|9|999992|992319|7673|
|12|999989|999958|31|
|13|999988|999981|7|
|14|999987|999986|1|
|15|999986|999986|0|
|24|999977|999977|0|
|48|999953|999953|0|

For this finite corpus the minimum uniform identifying window length is 15 consecutive primes (14 gaps): one repeated 14-prime pattern exists; every 15-prime pattern is distinct. Longer windows inherit injectivity from their first 15 primes. This threshold applies only to the bounded sample and is not a universal constant.

The unique repeated 14-prime pattern starts at 1-based indices 1472 and 3867:
- 12323,12329,12343,12347,12373,12377,12379,12391,12401,12409,12413,12421,12433,12437.
- 36473,36479,36493,36497,36523,36527,36529,36541,36551,36559,36563,36571,36583,36587.
- Ordered gaps: 6,14,4,26,4,2,12,10,8,4,8,12,4.
- Span D=114, rad(D)=114. Endpoint radicals 17471771214 and 152125892214 distinguish the two groups. FN057's exact reconstruction identity applies. The endpoint radical carries additional information, not a proof of compression. Knowing the starting prime directly would also resolve the translation ambiguity.

The scientific target is a finite-domain ambiguity function: how many candidates share a given projection, and how much additional registration information resolves the ambiguity? No proof of abc, absolute shtuka identification, general SAT speedup, or new w48 values. Python diagnostic only; no new native function slot.

Replay archive CIPC197-prime-pattern-replay.zip SHA256 a32052cfab77b6acd73b2e695b2f974ec043afd85d4257b60a587dbb382f828c; 4 files plus checksum manifest, ZIP CRC PASS. Primary sieve/window scan elapsed 2.255 seconds in this single exploratory run; no benchmark claim.

Native status: previous grouped CRT head run48793267525 failed strict Clippy on manual range predicate, not a reported arithmetic mismatch. Corrected predicate only, commit 0bfdcab8eadc9b5388aa472461f81049168af5aa. New gate pending; do not merge PR81 until complete. 
