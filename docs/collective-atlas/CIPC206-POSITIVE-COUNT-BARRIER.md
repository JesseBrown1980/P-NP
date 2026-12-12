# CIPC206 — Positive local feasibility is not a counting shortcut

## Constructive reduction

Let G be a simple graph with n vertices and m edges. For each edge uv introduce n+1 independent copies of a six-private-variable component with boundary u,v, private z,t1,...,t5, clauses (!u OR !v OR z) and both implication clauses for each equality ti=z.

The exact local table, in boundary order 00,01,10,11, is (2,2,2,1). Each of the four rows admits a witness. All private interiors are disjoint and each has exactly six connected private variables and two boundary variables. The decomposition is supplied; this is not a claim that the historical degree heuristic identifies every such decomposition.

Set B=2^(n+1). For a core assignment S (the chosen vertices), let b(S) count edges whose endpoints both lie in S. Its extension multiplicity is B^(m-b(S)). Thus the entire ordinary CNF count is

    Z = sum_{S subset V} B^(m-b(S)).
    I(G) = floor(Z / B^m).

The coefficient of B^m counts precisely the independent sets. Every coefficient is at most 2^n<B, so no carry changes that digit. The CNF has n+6(n+1)m variables and 11(n+1)m clauses. The transformation and extraction cost polynomial time in the graph size and the exact integer bit length. Consequently exact counting for this universally extendable pair-component class is #P-hard under a polynomial-time single-query counting reduction from #IndependentSet (a standard #P-complete problem). Membership in #P follows from ordinary CNF witness verification. This does not establish a lower bound on this specific w48 instance, nor settle P versus NP. It also does not rule out algorithms for special multiplicity tables or graph families.

The SAT decision for every instance constructed here is trivial; any core assignment lifts. This separates the actual constructive achievement of CIPC205 from the remaining counting challenge.

## Native checks

The new Rust test independently enumerates every labeled simple graph with one through six vertices (33,867), checks all 2,131,018 core rows, compares the extracted independent-set count with adjacency-based enumeration, reconstructs all base-B digits without carry, and directly enumerates raw clauses for all eleven graphs up to three vertices. The six-private-variable gadget is also checked by the existing registered DAG and the full local truth-table calculation. These finite controls check the formula; its general correctness follows from the proof above.

## Next useful targets

- Exact independent modular reconstruction of the completed w48 count, using source-authenticated local tables rather than trusting only the archived counter.
- Test structured special cases: rank-one pair factors, common separable factors, bounded separators and reusable low-width contraction kernels.
- Keep general P=NP, ordinary #SAT and weighted-count claims distinct.
