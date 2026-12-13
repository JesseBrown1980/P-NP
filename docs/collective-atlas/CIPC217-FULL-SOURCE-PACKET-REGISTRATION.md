# CIPC217 — full source incidence packet census

Source: original authenticated w48 CNF, archive SHA256 4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5; CNF SHA256 7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9. All 572 pair factors, 48 column equality vertices, 1,144 real incidences. Column degrees 14–31. Independent integer reference reconstructed incidence ownership directly from original CNF private components; native census candidate uses the authenticated table registration and must match the following exact measurements.

| Groups r | Label coordinates a | Nonempty unordered classes | Packets | Unused slots | Largest child incidence count |
|---:|---:|---:|---:|---:|---:|
|2|1|3|573|2|1145|
|2|2|9|308|88|1145|
|4|1|10|596|48|574|
|4|2|100|442|624|574|
|8|1|36|625|106|289|
|8|2|664|933|2588|289|
|16|1|136|691|238|145|
|16|2|998|1108|3288|145|
|32|1|468|846|548|81|
|32|2|1109|1140|3416|81|
|64|1|850|1016|888|49|
|64|2|1132|1142|3424|49|

Algorithm: independently assign left and right vertices in descending degree order to a currently least-loaded label (second coordinate uses a deterministic alternative tie order). Each side with M ports and maximum degree d has load at most floor((M-d)/r)+d: immediately before inserting the last vertex of a bin, its load is no larger than the mean assigned load; the bound is increasing in that vertex's degree. For each unordered label-pair vector, register all existing orientation classes in length 2^a packets, padding only within that vector. At equal-symbol coordinates, either bit denotes a copy; differing symbols encode orientation. Verify unique ownership and each slot orientation, then reconstruct each group's port count from the packet registry. Three planted corruptions per configuration (missing incidence, duplicate packet, wrong orientation) must fail. Four configurations meet largest_child < M/8, but their total child port count is 2M per mode tuple. Compact padding is a valid bounded registration, not the published common-padding/conditional-expectation collision bound. The largest child metric is a structural bound, not a contraction runtime measurement. No full recursive contraction or asymptotic claim. Native acceptance pending.
