# CIPC204 — six-variable local views are not the Brown B3 action

Date: 2026-12-11  
Status: exact finite group comparison; native Rust 1.81 test.

## Exact definitions

The CIPC169/CIPC170 local family has 12 permutations: six cyclic shifts of six positions and their reversals. It combines these with four XOR masks: 0, 21, 42, 63. A view acts on six Boolean assignment bits by permuting positions and XOR-complementing the registered bits.

CIPC145's geometric B3 family has all six permutations of three coordinates and all eight independent sign masks. Both sets have 48 elements, and each is closed under its own composition law. We exhaustively checked all 2,304 ordered products in each family.

## Distinguishing invariant

| Element order | Six-variable local group | Geometric B3 |
|---:|---:|---:|
| 1 | 1 | 1 |
| 2 | 23 | 19 |
| 3 | 2 | 8 |
| 4 | 8 | 12 |
| 6 | 10 | 8 |
| 12 | 4 | 0 |

The local group has four elements of order 12. B3 has no element of order 12 (its maximum element order is 6). The order histograms differ, so the groups are not isomorphic. A relabeling of the 48 IDs cannot identify the actions while preserving composition.

## Native verification

- Test: `native/src/cipc204_view_group.rs`
- Rust 1.81; integer-only; no dependencies.
- Checks both closures, all 2,304 products per group, and full element-order histograms.

## CIPC204 consequence

Keep CIPC169/CIPC170's six-variable local views, CIPC145/CIPC147's three-coordinate B3/Pascal/chamber action, and CIPC204's C3 index diagnostic distinct. The full 1,179-component CIPC203 native replay is accepted, but that does not provide a transport from the local action to B3. The next SAT-to-Brown integration must explicitly preserve source registration, weights, orientation, center/residual metadata, and decoder identity, then pass encode/decode, collision, exact-fill, first-overflow, and independent witness tests. Do not manufacture a mapping by matching the number 48.
