# CIPC-63 — Alternating Binary–Trianti Omega composition (independent control)

Status: exact independent control PASS; original CIPC-62 provenance HOLD; native hosted replay pending.

Source law: Asolaria commit 1c03dca255cd374ff7e6db19790c2317c1eb2c85, laws/RIME-27-LAWS-operator-original-2026-07-23/0UnM.md, blob 0ba9e9088d07f31f277aaa4db7dd5958d76a10cf (Laws 1, 4, 15).

Let A be the closure of the four 3-cycles (0 1 k), k=2,3,4,5, and their inverses. These are independently chosen control generators, not asserted to be the original CIPC-62 generators. Let tau=(0 1).

The independent exhaustive enumeration yields:
- tau alone: 2 states.
- ternary closure: 360 states, all even, diameter 6.
- combined closure: 720 states, 360 even and 360 odd, diameter 7.
- 720 forward and inverse shortest-path reconstructions PASS.
- mixed distance histogram: 0:1, 1:9, 2:44, 3:138, 4:254, 5:210, 6:61, 7:3.
- shortest words have 2964 operations total (mean 2964/720).
- naive fixed 4-bit operation selectors: 11856 bits across 720 words, before framing. This is not a storage compression claim.

Canonical frozen representation: parity bit e and rank r in the lexicographically sorted A6. Decode as tau^e a_r. A rank needs 9 fixed bits; parity plus rank needs 10. A direct S6 rank likewise needs 10 bits. Known-length paths and generator definitions must be charged if stored. Enumeration only establishes finite closure and executable reconstruction, not polynomial worst-case SAT discovery or arbitrary compression.

For S_n generally, A_n and any odd permutation generate S_n. A coordinate-permutation group is not the entire ternary vector space: permutations preserve symbol multiplicities. At 27/81 coordinate floors, use generator algebra and orbit certificates, not explicit factorial-size enumeration. Alternating frozen binary instructions with active order-three operations is an architecture; its empirical benefit must be measured.

Next: authenticate CIPC-62 source and replay its exact generator list, then compare binary-only multi-transposition control, ternary-only control, unrestricted mixed words, and enforced alternating words with paid identity/padding. Preserve shortest-path and byte-cost distinctions. No P=NP theorem claim.
