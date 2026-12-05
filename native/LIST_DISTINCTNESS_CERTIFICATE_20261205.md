# List-distinctness certificate import (2026-12-05)

Source: OpenAI November 24 preprint, pinned commit
3344da59991ed94f9ba711217b29c1d760badfa6,
[list.tex](https://github.com/openai/math/blob/3344da59991ed94f9ba711217b29c1d760badfa6/preprints/The-matrix-multiplication-exponent-is-nine-fourths-November-24-2026/build/list.tex)
(blob 2d09e2ab48a3f3435ffb68122d51a57b0d63f6fb);
[obstruction.tex](https://github.com/openai/math/blob/3344da59991ed94f9ba711217b29c1d760badfa6/preprints/The-matrix-multiplication-exponent-is-nine-fourths-November-24-2026/build/obstruction.tex).
For D_w on 2^w records of 2w bits, N=2w*2^w; the theorem asserts
superlinear trivalent volume for products of independently specified lists.
The circuit translation of Weis at
[eea4c995](https://github.com/danielweis/list-distinctness-circuits/tree/eea4c995b8693f510be51cb685765864863046fb)
uses a unique consistent internal assignment for an acyclic Boolean circuit.
Its Lean theorem realizes_of_circuit bounds volume by 2N+6g+4.
The formal superlinear results full_basis_complexity and deMorgan_complexity
use standard circuit definitions. Upstream replay is reported by Weis; our
separate [Matrix Laws PR 21](https://github.com/JesseBrown1980/The-matrix-law-essentials/pull/21)
schedules pinned fresh-kernel replay. It is not independently accepted here yet.

Native bounded checks: the source tagged-permutation construction uses one
distinctness test on tags and a signed sum of a second test on payloads.
For a permutation, expansion of the product of equality indicators proves
the identity, including reduction modulo 2, 3 and 5. The test covers all
h=1 inputs, all h=2 tag maps with 32 deterministic payload pairs each,
and explicit positive and corrupted permutations. A separate test enumerates
all binary truth tables for a two-gate acyclic circuit and verifies uniqueness
of the internal assignment. Distinctness within each list must not be confused
with distinctness across the concatenated lists.

These are finite semantic checks of two reductions, not a new proof of
ManyList, a measured superlinear lower bound, a proof of P=NP or P=BQP, or
a statement about cryptographic inversion. List distinctness already belongs
to P; a superlinear circuit lower bound is compatible with polynomial time.
Finite universe tabulation does not imply uniform polynomial resources as
instance size grows. Costs of preprocessing, storage, discovery and checking
must remain separate. Existing native acceptance CI is unchanged.
