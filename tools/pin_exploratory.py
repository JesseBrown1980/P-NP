#!/usr/bin/env python3
"""Regenerate policy/EXPLORATORY_PINNED.hbp from the tracked tree.

Membership mirrors native/src/policy.rs exactly: a tracked file is exploratory iff
it is an executable type (a .github/workflows/*.yml, or .py .js .cjs .mjs .jsx .ts
.tsx .json .sh) other than the accepted native workflow, OR a .rs outside
native/src/, and is not pinned in policy/LEGACY_PINNED.hbp.

software_status is always ACCEPTANCE_PENDING. The evidence= axis is preserved from
the existing manifest for unchanged paths and defaults to UNVERIFIED for new ones;
pinning never asserts that a file's mathematics was independently verified.

Run via `make pin-exploratory`, then review the diff before committing.
"""
import subprocess
import sys

ACCEPTED = ".github/workflows/pnp-native-certification.yml"
LEGACY = "policy/LEGACY_PINNED.hbp"
OUT = "policy/EXPLORATORY_PINNED.hbp"
EXEC_SUFFIX = (".py", ".js", ".cjs", ".mjs", ".jsx", ".ts", ".tsx", ".json", ".sh")
VALID_EVIDENCE = ("UNVERIFIED", "VERIFIED", "NOT_COMPUTED")

HEADER = """# P-NP exploratory research manifest — software acceptance PENDING
#
# Governs research machinery (cipc8x/cipc9x experiments, recovered historical
# Rust/Python, analysis workflows) that is NOT yet a Rust 1.81 native-accepted
# implementation and is NOT frozen legacy. Each file is pinned to its exact Git
# blob, so any edit fails the native acceptance gate until this manifest is
# regenerated (reviewed) and re-committed. See policy/NATIVE_ACCEPTANCE.md.
#
# software_status is ACCEPTANCE_PENDING for every record: pinned and controlled,
# but never promoted to native acceptance without full Rust 1.81 certification.
# evidence is a SEPARATE axis (UNVERIFIED | VERIFIED | NOT_COMPUTED): pinning a
# file does NOT assert its mathematics was independently verified; default is
# UNVERIFIED and must be set deliberately per file.
#
# Regenerate (reviewed changes only):  make pin-exploratory   then review the diff.
"""


def git(*args):
    return subprocess.run(["git", *args], capture_output=True, text=True, check=True).stdout


def executable_type(path):
    return path.startswith(".github/workflows/") or path.endswith(EXEC_SUFFIX)


def load_legacy():
    legacy = set()
    for line in open(LEGACY):
        if line.startswith("LEGACY|"):
            for field in line.split("|"):
                if field.startswith("path="):
                    legacy.add(field[5:].strip())
    return legacy


def load_prior_evidence():
    evidence = {}
    try:
        for line in open(OUT):
            if not line.startswith("EXPLORATORY|"):
                continue
            path = blob_ev = None
            fields = {k: v for k, _, v in (f.partition("=") for f in line.strip().split("|"))}
            if "path" in fields and fields.get("evidence") in VALID_EVIDENCE:
                evidence[fields["path"]] = fields["evidence"]
    except FileNotFoundError:
        pass
    return evidence


def main():
    legacy = load_legacy()
    prior = load_prior_evidence()
    files = [f for f in git("ls-files").splitlines() if f]
    exploratory = sorted(
        f for f in files
        if (executable_type(f) and f != ACCEPTED and f not in legacy)
        or (f.endswith(".rs") and not f.startswith("native/src/") and f not in legacy)
    )
    lines = [HEADER.rstrip() + "\n"]
    for f in exploratory:
        blob = git("hash-object", f).strip()
        ev = prior.get(f, "UNVERIFIED")
        lines.append(f"EXPLORATORY|path={f}|blob={blob}|software_status=ACCEPTANCE_PENDING|evidence={ev}|json=0\n")
    counts = dict(
        count=len(exploratory),
        workflows=sum(1 for f in exploratory if f.startswith(".github/workflows/")),
        rust=sum(1 for f in exploratory if f.endswith(".rs")),
        python=sum(1 for f in exploratory if f.endswith(".py")),
        json=sum(1 for f in exploratory if f.endswith(".json")),
        evidence_verified=sum(1 for f in exploratory if prior.get(f) == "VERIFIED"),
    )
    lines.append("EXPLORATORY_INVENTORY|" + "|".join(f"{k}={v}" for k, v in counts.items()) + "|json=0\n")
    open(OUT, "w").write("".join(lines))
    print(f"wrote {OUT}: {counts['count']} records "
          f"({counts['workflows']} workflows, {counts['rust']} rust, "
          f"{counts['python']} python, {counts['json']} json, "
          f"{counts['evidence_verified']} evidence-verified)", file=sys.stderr)


if __name__ == "__main__":
    main()
