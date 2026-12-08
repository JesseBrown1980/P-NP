# Reviewed regeneration of the exploratory research manifest.
#
# The native acceptance gate (native/src/policy.rs) pins every exploratory research
# file to its exact Git blob. When a pinned file legitimately changes, regenerate the
# manifest here, then REVIEW the diff before committing — the manifest is the control,
# so an unreviewed regeneration defeats it.
#
#   make pin-exploratory   # rewrite policy/EXPLORATORY_PINNED.hbp from the tracked tree
#   git diff policy/EXPLORATORY_PINNED.hbp   # review every changed hash before commit
#
# Membership mirrors policy.rs exactly: a tracked file is exploratory iff it is an
# executable type (workflow / .py .js .cjs .mjs .jsx .ts .tsx .json .sh) other than the
# accepted native workflow, or a .rs outside native/src/, and is not in LEGACY_PINNED.
# Existing records keep their evidence= value; new records default to UNVERIFIED.

.PHONY: pin-exploratory

pin-exploratory:
	@python3 tools/pin_exploratory.py
