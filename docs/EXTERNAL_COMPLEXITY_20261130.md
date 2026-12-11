# External complexity results and native acceptance gates — 2026-11-30

Status: EXTERNAL_REPORTED / INDEPENDENT_REPLAY_PENDING. No new P=NP theorem, no imported executable, no changes to running quantization experiments. Git object IDs below are source identities, not HBP/SHA-256 verification receipts. Scope: source inventory and proposed mathematical/experimental obligations only.

## Primary scope: finite-universe P=NP (operator clarification, 2026-11-30)

The primary target is exact decision and witness discovery for a declared finite universe, not a uniform asymptotic P vs NP separation. Choose and publish the domain D (valid encodings with explicit variable, clause and bit-length caps), deterministic machine model, address and state limits, and a finite resource budget B before certification. For every x in D, the solver must terminate within B, report the correct SAT/UNSAT decision and produce a verified witness for SAT. If exact counting is included, specify and certify it separately. For UNSAT, require independently checked exhaustive coverage or a sound proof. Record preprocessing, codex generation, all worker operations, memory, communication, storage, and reconstruction; distinguish cold from warm lookup. No particular universe size or budget is assumed approved yet.

Any fixed finite decidable domain admits a finite answer table in principle; its existence alone is not a meaningful speed or feasibility result. The research objective is a certified realizable finite budget, ideally better than matched exhaustive enumeration or lookup, with exact coverage and adversarial controls. Report finite completeness separately from bounded-width results, sampled experiments, and practical speed. A timeout is HOLD, not UNSAT. Conventional P and NP classify languages by asymptotic resource bounds; no claim of solving that problem follows from finite certification.

External VP/VNP and ETH results remain useful model-specific stress tests and candidate finite algorithm tools, not required conclusions of the finite research program. Keep their reported status and independent verification boundaries.

## Source ledger

Anthropic [VP ≠ VNP over every field](https://github.com/anthropics/formal-math/tree/main/vp-vnp), tree b076b4b081298c4e909bac3f87f0e4462d1fb2cb; README blob 20bb96a82948c9e04ebba09a7b3ee46929cbda8b. Reported lower bound m^(c(log m)^(1/3)) for Hamiltonian cycle over every field and permanent except characteristic two, including approximate circuits. Authors explicitly report no human mathematical check; their instructions provide Lean and second-kernel comparator replay. [Anthropic ETH](https://github.com/anthropics/formal-math/tree/main/eth), tree 6215627c537a6acb2f2d307021027e565b9bc111, is an additional external review target.

OpenAI [catalog](https://github.com/openai/math/blob/main/CONTENTS.md), blob 7d4a8770643439016a70f23a4524d0ebacc78900. The [November 23 VP/VNP paper](https://github.com/openai/math/tree/main/preprints/VP-and-VNP-are-different-November-23-2026), tree 7a69be355d50d7068f76275d06534ee94ccf62a2, is retained as its own version. [Family 378 ETH](https://github.com/openai/math/tree/main/preprints/The-Exponential-Time-Hypothesis-is-False-October-25-2026), tree af888004a466d32c7775fcbe5c3ea781b54c5f19, reports exact fixed-k CNF counting with polynomial space and time (n+m)^O_k(1) * 2^(n/(log n)^(1/2+o(1))). This is subexponential, not polynomial. [Lean scope 378](https://github.com/openai/math/blob/main/lean/docs/378.md).

### Family 379 — seven source objects

Base URL: https://github.com/openai/math/tree/main/preprints/ ; [Lean scope 379](https://github.com/openai/math/blob/main/lean/docs/379.md). The IDs are observed Git tree IDs for the respective directories.

| Source directory | Git tree | Native research target |
|---|---|---|
| Euclidean-geometry-in-the-asymptotic-spectrum-of-tensors-November-24-2026 | 95a20d9419d6e2b59207d0cfaa12d53a8e0b2954 | Tensor cost monotonicity under local maps; quantify communication, not just room count |
| Paths-trees-and-grids-separate-Valiants-hierarchy-November-24-2026 | 45475ff111371dfd37562ab28c56578d5c2c7c70 | Graph topology and separator-width scaling; grid state-sum reported lower bound n^Omega((log n)^(1/12)) |
| Circuit-lower-bounds-for-Hamiltonian-cycle-and-the-permanent-November-24-2026 | c78b679d5a8b181c835f540d058c281e60527691 | Reported exp(c(log N)^2/(log log N)^2) circuit bound; characteristic-2 exception for permanent |
| The-logarithmic-exponent-of-finite-Fourier-transforms-November-24-2026 | 7a9278478f2b46ebbbf5d0b379d93e1311f19f41 | Exact transform and batch control; field and roots-of-unity requirements |
| The-logarithmic-exponent-of-integer-multiplication-on-tapes-November-24-2026 | c7ea454cc48ca1b09a7d8e6a6e3d2f35a34f2ff2 | Bit complexity of address generation, large integers and reconstruction; reported upper bound, lower bound conditional on Weak ETH |
| The-matrix-multiplication-exponent-is-nine-fourths-November-24-2026 | 7bf17d8c0baeac9da1823a7c3049adf2172c1af7 | Compare formal arithmetic-gate complexity and native bit cost; reported exponent 9/4 |
| An-exponential-bound-for-sunflowers-November-24-2026 | 12a25c89d347b46e8ae16eca02b058d6f9ee18be | Candidate clause-family structure lemma; no assumption of equivalent SAT simplification |

## Acceptance targets (all OPEN)

- EXT01: pin exact external commits and file SHA-256; map paper statements to Lean statements, assumptions and axioms; run independently pinned Lean environments and where available a second kernel. Preserve original sources and scope gaps. Never treat a passing external build as proof of a different theorem.
- EXT02: native exact determinant via fraction-free elimination and permanent via subset DP, independently checked by permutation enumeration on small n; test integer, F2 and F3 separately (det=perm in F2); signed cancellation and all-ones n! fixtures; Hamiltonian-cycle polynomial tested separately. Use arbitrary precision or explicit overflow HOLD, never wrap silently. Formal polynomial circuit complexity is not inferred from numeric evaluation timings.
- EXT03: exact paths, trees, grids state sums on precommitted fixtures, measure separator width and resource growth. Require a proof-preserving reduction before applying an external arithmetic lower bound to a ternary/branching/lookup machine. Integer balanced ternary is not F3.
- EXT04: compare native least-action bounded-width solver, ordinary exact DP and fixed-k #SAT research baseline. Count all assignments exactly on small controls; verify witnesses independently; UNSAT must carry independently checked evidence; timeout is HOLD. Vary variable count, clause count, width, treewidth and adversarial hidden structure independently. SAT decision, search and counting have distinct complexity claims.
- EXT05: full cold-start cost ledger across all workers: input bits, preprocessing, codex generation, address generation, lookup, decompression/reconstruction, bit operations, memory/communication, persistent storage, total work and wall time. Charge advice/tables and build cost; distinguish cold/warm cache. Fixed capacity or a finite universe alone does not give a uniform polynomial family.
- EXT06: freeze holdout seeds before tuning; compare direct, memoized, shadow-addressed and no-cache arms using the same original instances; 64/256/1024/4096 floors and 3/27/81 rooms when supported, 16384 only after a separate admission gate. Track any GC deletion and source-free reconstruction; retain only approved artifacts with HBI/HBP and SHA-256 receipts, reject corruption, independently replay exact values. No extrapolation from compression ratios to SAT complexity.
- EXT07 (primary finite acceptance): precommit D and B; prove total correctness and termination for every valid instance in D within B, including construction, arithmetic, all workers and independent verification. Provide a complete coverage argument, exact worst-case resource bounds and matched finite baselines. A bounded-width result certifies only the stated restricted domain. Unrestricted asymptotic P vs NP is OUT OF SCOPE (OPEN in general), not a required project gate.

All executable implementation must comply with [native policy](../policy/NATIVE_ACCEPTANCE.md): Rust 1.81, exact integer/trit, locked offline release build, Clippy, source pins and independent checks. No changes to existing CI/workflows or experimental branch. External formal verification is separate from native software acceptance. Do not mark any EXT gate PASS until actual independent receipts exist.

Existing comparator: [least-action all-20 fan-in run 46164295646](https://github.com/JesseBrown1980/P-NP/actions/runs/46164295646) completed successfully; its bounded-width scope is not EXT07.
