# Classical balanced-ternary structured energy evidence — 2026-12-03

Scope: synthetic bounded ternary configurations only. This is not a lattice
cryptanalysis tool, general lattice algorithm, quantum-equivalent algorithm,
or complexity-class separation/equality claim.

## Original experiments, preserved without executable promotion

The following archival text files reproduce the original research source
byte-for-byte. Local independent reruns on December 3 passed 42 frontier/
uniform reference comparisons and nine nonuniform reference comparisons.

| Archive | SHA-256 | Git blob |
|---|---|---|
| ternary_structured_energy.py.txt | 3b961582443ea74ef6ff483272bdc9d5fd6b7a08112637132cd861d160c8d852 | 4bdd56ca7bca52f924b5d0624e3132686a6ff713 |
| ternary_nonuniform.py.txt | 6e68690695ea6b8f806d6f216fdc8abae950436cd81b6d5886d25d26affa1675 | 2d9968d1d1bdaf25e11a92b2f2d5c774205fba33 |

These Python source archives are evidence only, not accepted native
software. Native port and policy acceptance are separate.

| n | width 3 updates | width 4 updates | uniform dense cells | two-group cells | two-group energy bins |
|---:|---:|---:|---:|---:|---:|
| 27 | 93732 | 307455 | 406 | 12600 | 1106 |
| 60 | 577545 | 2067114 | 1891 | 246016 | 5988 |
| 81 | 1099752 | 4000542 | 3403 | 777483 | 11141 |

Exact multiplicities sum to 3^n. At n=81 this is
443426488243037769948249630619149892803. No wall-clock advantage over
arbitrary algorithms is claimed. Update counts exclude setup and are not
elapsed times. The original research used Python timing instrumentation;
no floating-point arithmetic is needed for the energy or counts.

## General fixed-group identity

For disjoint groups A_a, group sizes n_a, uniform diagonal d_a, within-group
coupling W_aa and between-group coupling W_ab=W_ba, define Q_a=sum z_i^2
and S_a=sum z_i on group a. The complete synthetic energy is exactly

    sum_a d_a Q_a
      + sum_a W_aa (n_a Q_a - S_a^2)
      + sum_{a<b} W_ab (n_b Q_a + n_a Q_b - 2 S_a S_b).

Proof: expand each square and collect diagonal and cross terms. Within
group a, sum_{i<j}(z_i-z_j)^2 = n_a Q_a-S_a^2. Between groups a,b,
the cross sum is n_b Q_a+n_a Q_b-2 S_a S_b.

If p_a and m_a are the counts of plus and minus trits, Q_a=p_a+m_a,
S_a=p_a-m_a. The exact multiplicity is the product of multinomial
coefficients n_a!/(p_a! m_a! (n_a-p_a-m_a)!). The number of aggregate
cells is the product of binomial(n_a+2,2); for fixed g groups this is
O(n^(2g)) in the number of aggregate evaluations, excluding arithmetic
bit cost. Global inversion has one fixed configuration (all zero);
all other configurations occur in opposite pairs. At occupancy level,
there are additional fixed cells with p_a=m_a for every group. They
must NOT be doubled.

This proof applies only to the explicit block-constant coupling family.
Arbitrary nonuniform interactions and quantum computational advantage
are not established.

Next: Rust 1.81 exact native replay with three groups, frozen occupancy
tables, independent direct energy enumeration, wide counts, and
hosted native policy acceptance.
