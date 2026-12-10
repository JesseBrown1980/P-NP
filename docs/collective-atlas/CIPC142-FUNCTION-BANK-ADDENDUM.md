# CIPC142–149 collective function bank addendum

Historical function IDs FN-001–020 remain unchanged. This is a documentation-only register; native acceptance is separate.

## FN-021 — Row-oriented fixed-point Cholesky

- input: symmetric integer AQ, row radii, positive scale and shift
- algorithm: row-major triangular factor recurrence, floor quotient, binary-search integer square root
- evidence: 5/5 original D3P CHQ1 pieces; Rust 1.81 compiled with overflow checks
- source: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/blob/988811682899953041653b568ea4b1b0e37e2356/tests/cipc141_chq_independent.rs
- receipt: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/actions/runs/48611202346
- scope_limit: shared matrix assembly; original one-square verifier only; Clippy warning at original run

## FN-022 — Exact row residual positivity

- input: AQ, integer triangular L, row radii rr, tau, scale S
- identity: slack_i = S*AQ_ii - (LL^T)_ii - sum_{j!=i}|S*AQ_ij-(LL^T)_ij| - S*(rr_i+tau)
- evidence: five original 62-bit least slack values verified, minimum 4609735151533046376
- receipt: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/actions/runs/48611202346
- scope_limit: no independent validation of all radii or all correction assembly

## FN-023 — Reverse-Horner residue checksum

- input: ordered signed integer words w_0,...,w_(N-1)
- identity: Horner from last to first: h=3*h+w mod (2^61-1); equals sum w_i*3^i mod (2^61-1)
- evidence: 243 synthetic exact BigInt comparisons and five native source-bound CHQ1 comparisons
- receipt: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/actions/runs/48611202346
- scope_limit: checksum not cryptographic; separate SHA-256 required

## FN-024 — Ordered plaquette derivative and sparse bilinear contraction

- input: four oriented gauge links and registered transported columns
- algorithm: insert signed quaternion generators in ordered products; independently contract W^T H_p W by sparse column support
- evidence: Original hosted Wilson job PASS: 11664 plaquette entries, 4148640 projected Wilson entries, 9720 nonzero sign controls
- source: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/blob/d653053eb6b4002b6935de6c65174b2f1144dc7b/tests/cipc143_ordered_wilson.py
- scope_limit: shared source interval primitives, geometry and transported basis; face correction open
- receipt: https://github.com/JesseBrown1980/yang-mills-4-dimensional-continum-proof/actions/runs/48647273064

## FN-025 — Signed Pascal directional view registration

- evidence: 3,6,12,24,48 exact coordinate and multinomial weight diagnostics; 24 subset not composition closed
- source: docs/collective-atlas/CIPC145-PASCAL-SIGNED-VIEWS.md
- scope_limit: candidate coordinate views only; historical Pi unresolved; native and physical gauge-field tests pending

## Updated verification status

CIPC142 original matrix assembly plus independent native residual: 480/480 PASS (run 48647273064). CIPC148 projected face: 4148640 comparisons PASS (run 48654378277). CIPC147 two native tests passed within 118/118 Rust tests; full software gate initially rejected the JSON documentation extension. This Markdown register replaces that file without changing policy or legacy inventory. Full independent augmented assembly, uniform background, continuum and general P=NP remain open.
