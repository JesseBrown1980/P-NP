# CIPC-22 — single capacity 43,046,721

Parent ledger SHA 024a794441173e9aaa1bda2cd9385037143878db6f23cacdb8830ebd78f7717c. Precommitted protocol at ff250c874a41ec1291ec51594a615437e9ac33dc, protocol SHA 1d48679c288cecc42453ecbce1034dbca91461aa872e8974171ef938da30c7e4.

## Full-capacity structured wave control
C=3^16, H=(C-1)/2=21,523,360. W_t[i]=A*(H-min(d,C-d)), d=(i-t) mod C. Cyclic shift S^n, Omega T^k S^n T^-k, T rotates adjacent triples. Four integer amplitudes 1,3,9,27; all 132 comparison gates, 36 phase evaluations passed including reverse playback. At t=16M, next maximum t=C, jump=27,046,721. Exact shift period C. Tested 27, jump and 3^80+jump, with correct exponent reduction before fixed-width indexing. Peak heights 21,523,360; 64,570,080; 193,710,240; 581,130,720. Single local timing per amplitude: 27 direct steps ~0.755–0.771 sec versus one np.roll ~0.027 sec. This constructed model is NOT a fitted or predicted coin wave.

## Historical common holdout
61 prefixes, 3–16M training, all on original 16M holdout; four original frozen rank/occupancy checkpoints reproduced. Hits 1045–1049/10000, last 1047. 1958 candidate replacements, gains 5/losses 6, matched ideal-hash expected discordance 13.762749. Correlated retrospective comparisons, no forecast.

## Fresh experiment
17,000,000 training, 10,000 fresh evaluation; cumulative canonical attempts 4,352,750,612. Final ledger SHA 59fd0cd328b5d9712badb82e45897a02b36a4c64fddad4a3bcfe639760cc770d. Three bounded batches 16,419,000;16,859,000;17,000,000; only 16M/17M scored on fresh holdout. Fixed 996, random control 1043. Gate1 (at least one retained observation) hits 1001 at both, 9 paired wins and 4 losses versus fixed, raw p=0.266845703; gates 2/3/9/27 996 at both. No corrected passes. Gate1 eligible holdout 2124->2242, occupied 9,023,691->9,520,040 (20.96255%->22.11560%), retained observations 10,127,932->10,760,222. Gate2 occupied 1,020,779->1,140,957; gate3 78,577->93,150; gate9/27 none. 65 sampled canonical blocks / 16,555 attempts; 320 sampled independent ranking checks; all holdout canonical hashes checked. Shared SHA backend, sampled minimality, evaluation contexts known before rank freeze. No prediction advantage or future accuracy peak established.

## Next route
Retain original gate1 and fixed baseline. Aim 20M (~25.47% expected coverage) then 43,046,721 training (~46.89% expected coverage), then 47.15M (~50%). Measure fraction with >=2,>=3 exposures, not just occupancy. Use uniform occupancy model as estimate only. Complete sparse delta replay and original native Rust/Shadow Play integration; no assumed accuracy gain.

## Archive
[Drive folder](https://drive.google.com/drive/folders/1O7-0A-IzoHSv_qU22hixqSKZ6DYvlRDu). Two parts and SHA manifest uploaded. Archive SHA 73d210290005345b376a5dbc9bd838c873705a1813a9814158c280e5fe2c1701. Includes exact 40MB ledger tail, delta (632276 keys,632290 observations, SHA of ordered LE keys/counts 5eb43c0c527e22cf6f5412128381b0989331985cf03d5f55e674b581b55c32dc), wave and learning tables, scripts, frozen rankings, masks, logs. Full delta replay pending. No background process. No cryptographic prediction, physical wave or P=NP claim.