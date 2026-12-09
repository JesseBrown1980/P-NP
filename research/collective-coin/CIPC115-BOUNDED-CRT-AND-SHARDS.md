# CIPC115 — bounded CRT and restartable shards
2026-12-09. Exploratory integer-only Python/NumPy. Parent CIPC114 SHA256 faaa8e7b524f221cf7bf3992d906d5cddd7bf7e1299b79b04d02337e4cebc5e8 and CIPC98 SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5 verified; CIPC114 verifier passed.

For nonnegative factors, sum_x product_j g_j(x) <= (sum_x g_0(x))*product_{j>0} max_x g_j(x). Partition each elimination bucket into groups bounded by union scope cap including eliminated variable; sum the first group, maximize the remainder. Monotonicity gives rigorous integer upper bound U. Use min(U,2^n product max(f)) for normalized CRT reconstruction. Separate explicit binary-index verifier checks every group, coverage, and upper bound. 84 random models including zeros and isolated variables checked against brute force, full-scope cap gives exact count.

Matched w48 base0 sub0, median of three isolated sequential trials per arm (21 trials):
|scope cap|lanes|primes|median seconds|median peak RSS MiB|
|---:|---:|---:|---:|---:|
|basic|4|24|0.8690|152.3|
|8|1|18|0.7815|110.2|
|8|2|18|0.9667|124.1|
|8|4|18|0.7240|152.3|
|8|8|18|0.6561|224.0|
|12|4|17|0.6589|153.0|
|16|4|17|0.6984|158.4|
Elapsed includes restriction, normalization, bound, residues and CRT; excludes module startup and prime generation. First command timed out after 19 trials, remaining two completed separately. Basic bound 719 bits; cap8 531; cap12 510; cap16 492. Single context, no general best-policy claim. Cap8/4 used for new slice and shard pilot before selecting further policy.

Original base3: 16 sub-slices, 288 prime residues vs 397 under basic bound; bound bits 520–539. Separate arbitrary-precision count comparison 16/16, aggregate decimal ASCII SHA256 e0d2ea2c0f3dbed0d9eb980978489f0ddefdf7e1d51bffdd38d6e850c3246a19. Integer 4.7627s vs four-worker CRT 2.9486s (different worker counts). Separate verifier: 37 receipts, 20 distinct bounds, 17 fresh raw residues, 19 mutated plans rejected, 37 altered counts inconsistent with residues.

Shard manifest SHA256 b6788d08160957468600ee02ccd9cb1c26272d7a18e65e743b7ae3d4e877b9db partitions bases 4..8191 into 128 disjoint ranges and binds source, schedule, producer, verifier, parent archive, cap8 and four-lane policy. Local restartable runner pilot base4: 16 sub-slices, 288 CRT residues, all checked with explicit bound proof, fresh raw prime, and separate exact integer evaluator. Decimal ASCII count SHA256 381f216d5aaee4a23594bd7bb078717346a9ddb4d7af0b01743344d52d692852. Atomic receipt and resume verification PASS. Total 5/8192 original bases, 80/131072 sub-slices, 8187 original bases outstanding. No hosted dispatch, no completed shard, no full fan-in implementation, no complete w48 count. Prior bases0..3 require authenticated receipt ingestion at eventual fan-in.

Archive CIPC115-bounded-CRT-and-shards.zip SHA256 f063cbd86bfd8e7a1ec91f4082ba13158612b2106319c3a883d6f8b994d58058 contains executable source, parent archive, benchmark and count receipts, shard plan, pilot checkpoint and checksums. Archive supplied in conversation, not committed here. Rust 1.81 unavailable locally; native acceptance and external review pending. Main unchanged.

Next: test adaptive cap8/cap12 policy across diverse contexts; implement fail-closed final fan-in with authenticated prior receipts; port and certify native arithmetic, then staged hosted shard execution. No P=NP or absolute minimum claim.
