# CIPC204C timing and memory ledger — 2026-12-12

## Purpose and scope

This record captures timing and process-memory measurements from isolated Rust test subprocesses for the finite CIPC204C source/payload set. Timings are integer nanoseconds emitted by the CI runner. The baseline is a single sample; the cached implementation reports five samples with minimum, median, and maximum. These are implementation measurements for this workload, not an asymptotic complexity result or a general SAT performance claim.

Two full Rust 1.81 CI runs are compared:

- Baseline, before caching the parsed raw CIPC58 bank: run [48991660579](https://github.com/JesseBrown1980/P-NP/actions/runs/48991660579), commit `4624838e939f6af84b67e475884cb8aa441da013` (one timing sample).
- Cached-bank implementation with five-sample min/median/max: run [48993462384](https://github.com/JesseBrown1980/P-NP/actions/runs/48993462384), commit `9fa4df3a8187d70cf05bc6526cfe5948cec23866`.

Both full workflows completed successfully. The five-sample run passed 190 native tests, zero-warning Clippy, locked release build, and all subsequent workflow checks.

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

The first run is a single sample. The cached implementation is five samples; the table reports its median and its min–max interval. The “change” column compares the original single sample with the cached median, so it is indicative rather than a controlled statistical effect.

| Stage | Baseline single sample | Cached median (min–max) | Indicative change |
|---|---:|---:|---:|
| Original bank parse | 1.178 ms | 1.960 ms (1.917–2.989) | not directly comparable |
| Address generation | 5.139 ms | 5.100 ms (5.079–6.140) | similar |
| Resident insertion | 64.209 ms | 12.276 ms (11.959–14.136) | 80.9% lower |
| Resident export | 65.072 ms | 12.234 ms (12.193–12.864) | 81.2% lower |
| Resident import | 65.031 ms | 12.499 ms (12.407–12.574) | 80.8% lower |
| Escape-store construction | 43.175 ms | 8.284 ms (8.206–8.441) | 80.8% lower |
| Escape-store export | 42.893 ms | 6.718 ms (6.700–6.730) | 84.3% lower |
| Escape-store import | 41.348 ms | 6.783 ms (6.744–6.829) | 83.6% lower |
| Four-stream generation | 85.458 ms | 15.331 ms (15.271–15.793) | 82.1% lower |
| Four-stream encode/decode | 103.860 ms | 99.906 ms (93.611–101.011) | broadly similar |
| Independent witness verification | 1.676 ms | 1.493 ms (1.478–1.535) | broadly similar |
| Restored-store lookups | 21.539 ms | 1.423 ms (1.402–1.430) | 93.4% lower |

The strongest improvement is in store validation and repeated lookup. The source-bank cache reuses the raw bank after authenticating it once; this avoids reparsing and reconstructing the source bank on every insert/export/import/lookup path. The packet encode/decode and witness-verification stages are broadly similar between these samples. The baseline is only one sample, so percentage changes should be read as indicative, not as a benchmark guarantee.

The cached run repeats each timed stage five times. Each packet replay sample decodes 16,384 records; each lookup sample visits 375,796 clause records. The reported medians are computed from integer nanosecond samples.

## Process RSS

| Reading | Baseline single sample | Cached five-sample run |
|---|---:|---:|
| RSS at subprocess start | 4,636 KiB | 4,556 KiB |
| RSS after both stores restored | 7,312 KiB | 7,456 KiB |
| Increase at store stage | 2,676 KiB | 2,900 KiB |
| RSS after full replay/lookups | 10,648 KiB | 10,696 KiB |
| Increase after full workload | 6,012 KiB | 6,140 KiB |
| Process high-water RSS | 10,648 KiB | 10,696 KiB |

The resident store serializes to 9,085 bytes; the escape store serializes to 3,367 bytes; and the original bank is 3,108 bytes. Their combined serialized size is 15,560 bytes. These byte counts must not be confused with process RSS. The cached implementation has a similar process-level RSS footprint; the cache trades a small amount of resident source data for lower repeated parsing work.

## Finite source inventory

- 9 original source-bank entries, 206 source clauses.
- 27 C3-oriented bank descriptors, 618 stored clause records.
- 9 source-derived literal escape descriptors, 206 stored clause records.
- 36 distinct descriptor digests, 824 stored clause records in total.
- ResidentStore: capacity 27, 9,085 serialized bytes.
- EscapePayloadStore: capacity 9, 3,367 serialized bytes.

## Claim boundary

The accepted work establishes exact finite packet reconstruction, source-bound payload resolution, and the measured behavior of these two stores for this archived dataset. It does not establish a general polynomial-time algorithm for arbitrary CNF formulas, a larger unmeasured payload capacity, or P=NP.
