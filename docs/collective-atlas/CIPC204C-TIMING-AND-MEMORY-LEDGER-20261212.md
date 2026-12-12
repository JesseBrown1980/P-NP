# CIPC204C timing and memory ledger — 2026-12-12

## Purpose and scope

This record captures single-run measurements from an isolated Rust test subprocess for the finite CIPC204C source/payload set. Timings are integer nanoseconds emitted by the CI runner. They are implementation measurements for this workload, not an asymptotic complexity result or a general SAT performance claim.

Two full Rust 1.81 CI runs are compared:

- Baseline, before caching the parsed raw CIPC58 bank: run [48991660579](https://github.com/JesseBrown1980/P-NP/actions/runs/48991660579), commit `4624838e939f6af84b67e475884cb8aa441da013`.
- Cached-bank implementation: run [48992567370](https://github.com/JesseBrown1980/P-NP/actions/runs/48992567370), commit `36c5250b41afe07787aaf6af36864f9e7a82b3a9`.

Both full workflows completed successfully. The latter passed 190 native tests, zero-warning Clippy, locked release build, and all subsequent workflow checks.

## Measurement setup

A subprocess runs only the cost-ledger test. It measures:

1. Parse and authenticate the original 3,108-byte CIPC58 bank.
2. Generate the 27 address payloads.
3. Insert, export, and import the 27-entry ResidentStore.
4. Build, export, and import the nine-entry EscapePayloadStore.
5. Generate the four 4,096-record streams.
6. Encode and decode all four mode-one packets (16,384 decoded records).
7. Recompute source and independent literal witness/count checks.
8. Read all 16,384 records from the restored stores (375,796 clause-record lookups).

All stage times are recorded with integer nanosecond counters. Process RSS is sampled before construction, after both stores have been restored, and after the full replay and lookup workload. These are process-level readings, not memory attributed solely to either store.

## Timing comparison

| Stage | Before bank cache | After bank cache | Single-run change |
|---|---:|---:|---:|
| Original bank parse | 1.178 ms | 3.416 ms | slower in this sample |
| Address generation | 5.139 ms | 10.000 ms | slower in this sample |
| Resident insertion | 64.209 ms | 21.620 ms | 66.3% lower |
| Resident export | 65.072 ms | 18.799 ms | 71.1% lower |
| Resident import | 65.031 ms | 18.986 ms | 70.8% lower |
| Escape-store construction | 43.175 ms | 12.643 ms | 70.7% lower |
| Escape-store export | 42.893 ms | 10.257 ms | 76.1% lower |
| Escape-store import | 41.348 ms | 10.359 ms | 74.9% lower |
| Four-stream generation | 85.458 ms | 23.551 ms | 72.4% lower |
| Four-stream encode/decode | 103.860 ms | 158.400 ms | slower in this sample |
| Independent witness verification | 1.676 ms | 2.443 ms | slower in this sample |
| Restored-store lookups | 21.539 ms | 7.005 ms | 67.5% lower |

The store-related timings improve substantially after parsed-bank reuse. Several other timings move in the opposite direction between the two samples, showing why these individual CI runs should not be treated as benchmark averages. A repeated, controlled benchmark would be needed for a reliable performance characterization.

## Process RSS

| Reading | Before bank cache | After bank cache |
|---|---:|---:|
| RSS at subprocess start | 4,636 KiB | 4,552 KiB |
| RSS after both stores restored | 7,312 KiB | 7,392 KiB |
| Increase at store stage | 2,676 KiB | 2,840 KiB |
| RSS after full replay/lookups | 10,648 KiB | 10,380 KiB |
| Increase after full workload | 6,012 KiB | 5,828 KiB |
| Process high-water RSS | 10,648 KiB | 10,380 KiB |

The resident store serializes to 9,085 bytes; the escape store serializes to 3,367 bytes; and the original bank is 3,108 bytes. Their combined serialized size is 15,560 bytes. These byte counts must not be confused with process RSS.

## Finite source inventory

- 9 original source-bank entries, 206 source clauses.
- 27 C3-oriented bank descriptors, 618 stored clause records.
- 9 source-derived literal escape descriptors, 206 stored clause records.
- 36 distinct descriptor digests, 824 stored clause records in total.
- ResidentStore: capacity 27, 9,085 serialized bytes.
- EscapePayloadStore: capacity 9, 3,367 serialized bytes.

## Claim boundary

The accepted work establishes exact finite packet reconstruction, source-bound payload resolution, and the measured behavior of these two stores for this archived dataset. It does not establish a general polynomial-time algorithm for arbitrary CNF formulas, a larger unmeasured payload capacity, or P=NP.
