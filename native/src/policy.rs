//! Fail-closed, source-pinned cutover gate. Historical implementations stay
//! byte-for-byte immutable and receive FAIL_NATIVE_ACCEPTANCE, never promotion.
//! New executable implementation is allowed only in the Rust 1.81 native tree.
//!
//! Three disjoint categories, none weakening another:
//!
//! * legacy (`LEGACY_PINNED.hbp`): immutable historical software, FAIL_NATIVE_ACCEPTANCE.
//! * exploratory (`EXPLORATORY_PINNED.hbp`): research machinery, hash-pinned but ACCEPTANCE_PENDING, never promoted without full native certification.
//! * accepted native: Rust 1.81 sources under `native/src/`, the only certified tier.
//!
//! `evidence` is a separate axis from software acceptance and is not asserted by pinning.
//! The lexical screen on exploratory Rust rejects forbidden float/unsafe identifiers; it is
//! a screen, not the full integer-only certification (Clippy `-F float_arithmetic` plus the
//! compiled-IR scan) that only `native/src/` receives. A tracked executable file in none of
//! these manifests is rejected.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

const MANIFEST: &str = include_str!("../../policy/LEGACY_PINNED.hbp");
const EXPLORATORY: &str = include_str!("../../policy/EXPLORATORY_PINNED.hbp");
const ACCEPTED_WORKFLOW: &str = ".github/workflows/pnp-native-certification.yml";
const EXPECTED_LEGACY: usize = 54;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Audit {
    pub legacy_failed: usize,
    pub pinned_workflows: usize,
    pub pinned_scripts: usize,
    pub accepted_native_sources: usize,
    pub exploratory_pending: usize,
    pub exploratory_rust_scanned: usize,
    pub exploratory_evidence_verified: usize,
}

fn exec_git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let result = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("unable to run git: {e}"))?;
    if !result.status.success() {
        return Err(format!("git command failed: {}", args.join(" ")));
    }
    Ok(result.stdout)
}

fn pinned_legacy() -> Result<BTreeMap<String, String>, String> {
    let mut found = BTreeMap::new();
    for line in MANIFEST.lines().filter(|line| line.starts_with("LEGACY|")) {
        let mut path = None;
        let mut blob = None;
        let mut failed = false;
        for field in line.split('|').skip(1) {
            if let Some(value) = field.strip_prefix("path=") {
                path = Some(value.to_owned());
            }
            if let Some(value) = field.strip_prefix("blob=") {
                blob = Some(value.to_owned());
            }
            if field == "software_status=FAIL_NATIVE_ACCEPTANCE" {
                failed = true;
            }
        }
        let path = path.ok_or("missing manifest path")?;
        let blob = blob.ok_or("missing manifest hash")?;
        if !failed || blob.len() != 40 || !blob.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("malformed pinned legacy record: {path}"));
        }
        if found.insert(path.clone(), blob).is_some() {
            return Err(format!("duplicate legacy path: {path}"));
        }
    }
    if found.len() != EXPECTED_LEGACY {
        return Err(format!("legacy inventory count must remain {EXPECTED_LEGACY}"));
    }
    Ok(found)
}

/// Exploratory research manifest: path -> (git blob, evidence axis). Software status
/// is ACCEPTANCE_PENDING on every record; any attempt to record a different status
/// (e.g. a self-promotion to accepted) is rejected as malformed.
fn pinned_exploratory() -> Result<BTreeMap<String, (String, String)>, String> {
    parse_exploratory(EXPLORATORY)
}

fn parse_exploratory(text: &str) -> Result<BTreeMap<String, (String, String)>, String> {
    let mut found = BTreeMap::new();
    for line in text.lines().filter(|line| line.starts_with("EXPLORATORY|")) {
        let mut path: Option<String> = None;
        let mut blob: Option<String> = None;
        let mut status: Option<String> = None;
        let mut evidence: Option<String> = None;
        // Reject any duplicated field within a record (e.g. two conflicting
        // software_status values) rather than silently taking the first.
        for field in line.split('|').skip(1) {
            let Some((key, value)) = field.split_once('=') else { continue };
            let slot = match key {
                "path" => &mut path,
                "blob" => &mut blob,
                "software_status" => &mut status,
                "evidence" => &mut evidence,
                _ => continue,
            };
            if slot.is_some() {
                return Err(format!("duplicate field '{key}' in exploratory record"));
            }
            *slot = Some(value.to_owned());
        }
        let path = path.ok_or("missing exploratory path")?;
        let blob = blob.ok_or_else(|| format!("missing exploratory hash: {path}"))?;
        let status = status.ok_or_else(|| format!("missing exploratory software_status: {path}"))?;
        let evidence = evidence.ok_or_else(|| format!("missing exploratory evidence axis: {path}"))?;
        // Category separation: the exploratory tier may never claim a native source
        // or the accepted certification workflow; those are the certified tier.
        if path.starts_with("native/src/") || path == ACCEPTED_WORKFLOW {
            return Err(format!("exploratory manifest must not claim a native/accepted path: {path}"));
        }
        if status != "ACCEPTANCE_PENDING" {
            return Err(format!("exploratory software_status must be ACCEPTANCE_PENDING, never promoted: {path}"));
        }
        if blob.len() != 40 || !blob.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("malformed exploratory blob hash: {path}"));
        }
        if !matches!(evidence.as_str(), "UNVERIFIED" | "VERIFIED" | "NOT_COMPUTED") {
            return Err(format!("exploratory evidence must be UNVERIFIED, VERIFIED or NOT_COMPUTED: {path}"));
        }
        if found.insert(path.clone(), (blob, evidence)).is_some() {
            return Err(format!("duplicate exploratory path: {path}"));
        }
    }
    Ok(found)
}

fn executable_legacy(path: &str) -> bool {
    path.starts_with(".github/workflows/")
        || [".py", ".js", ".cjs", ".mjs", ".jsx", ".ts", ".tsx", ".json", ".sh"]
            .iter()
            .any(|suffix| path.ends_with(suffix))
}

fn forbidden_native_identifiers(source: &str) -> Result<(), String> {
    // Lexical identifier gate on executable source lines. Compiler tests and
    // offline locked Clippy provide an independent second acceptance layer.
    for (line_number, line) in source.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        for token in code.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if matches!(token, "f32" | "f64" | "unsafe" | "serde" | "serde_json"
                            | "JavaScript" | "v8" | "nodejs") {
                return Err(format!("forbidden identifier '{token}' on line {}",
                                   line_number + 1));
            }
        }
    }
    Ok(())
}

pub fn check_repository(root: &Path) -> Result<Audit, String> {
    let original = pinned_legacy()?;
    let exploratory = pinned_exploratory()?;
    let tracked = exec_git(root, &["ls-files", "-z"])?;
    let filenames: Vec<String> = tracked.split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| String::from_utf8(name.to_vec()).map_err(|_| "non-UTF8 file"))
        .collect::<Result<_, _>>()?;
    let current: BTreeSet<String> = filenames.iter().cloned().collect();
    let mut scripts = 0;
    let mut workflows = 0;
    for (file, sha) in &original {
        if !current.contains(file) {
            return Err(format!("legacy evidence removed: {file}"));
        }
        let hash = exec_git(root, &["hash-object", file])?;
        let actual = String::from_utf8(hash).map_err(|_| "invalid git hash")?;
        if actual.trim() != sha {
            return Err(format!("historical source changed without native recertification: {file}"));
        }
        if file.starts_with(".github/workflows/") {
            workflows += 1;
        } else {
            scripts += 1;
        }
    }
    for (file, (blob, _evidence)) in &exploratory {
        if original.contains_key(file) {
            return Err(format!("path pinned as both legacy and exploratory: {file}"));
        }
        if !current.contains(file) {
            return Err(format!("pinned exploratory evidence removed: {file}"));
        }
        let hash = exec_git(root, &["hash-object", file])?;
        let actual = String::from_utf8(hash).map_err(|_| "invalid git hash")?;
        if actual.trim() != *blob {
            return Err(format!("exploratory source changed without recertification: {file}"));
        }
    }
    let mut native = 0;
    let mut exploratory_rust = 0;
    for file in &filenames {
        if executable_legacy(file) && file != ACCEPTED_WORKFLOW
            && !original.contains_key(file)
            && !exploratory.contains_key(file)
        {
            return Err(format!("non-native executable is not accepted: {file}"));
        }
        if file.ends_with(".rs") {
            if file.starts_with("native/src/") {
                native += 1;
                // The auditor's own literal fixture strings have names of
                // forbidden tokens; scan every OTHER executable Rust module.
                if file != "native/src/policy.rs" {
                    let body = std::fs::read_to_string(root.join(file))
                        .map_err(|e| format!("cannot inspect {file}: {e}"))?;
                    forbidden_native_identifiers(&body)
                        .map_err(|e| format!("{file}: {e}"))?;
                }
            } else if exploratory.contains_key(file) {
                // Exploratory Rust: hash-pinned above, lexically screened here for
                // forbidden float/unsafe identifiers (mandatory, no exemptions). This is
                // a screen, not full integer-only certification, and is never counted as
                // native-accepted.
                let body = std::fs::read_to_string(root.join(file))
                    .map_err(|e| format!("cannot inspect {file}: {e}"))?;
                forbidden_native_identifiers(&body)
                    .map_err(|e| format!("{file}: {e}"))?;
                exploratory_rust += 1;
            } else {
                return Err(format!("new Rust implementation outside native crate: {file}"));
            }
        }
    }
    let cargo = std::fs::read_to_string(root.join("native/Cargo.toml"))
        .map_err(|e| format!("Cargo manifest missing: {e}"))?;
    if !cargo.contains("rust-version = \"1.81.0\"")
        || !cargo.contains("edition = \"2021\"")
        || !cargo.contains("[dependencies]\n\n[profile.release]")
    {
        return Err("Rust 1.81, no third-party crates, and locked exact arithmetic required"
                   .to_owned());
    }
    let toolchain = std::fs::read_to_string(root.join("native/rust-toolchain.toml"))
        .map_err(|e| format!("toolchain missing: {e}"))?;
    if !toolchain.contains("channel = \"1.81.0\"")
        || !toolchain.contains("\"clippy\"") {
        return Err("pinned Rust 1.81 and Clippy are mandatory".to_owned());
    }
    if native < 5 {
        return Err("native implementation absent".to_owned());
    }
    Ok(Audit {
        legacy_failed: original.len(),
        pinned_workflows: workflows,
        pinned_scripts: scripts,
        accepted_native_sources: native,
        exploratory_pending: exploratory.len(),
        exploratory_rust_scanned: exploratory_rust,
        exploratory_evidence_verified: exploratory
            .values()
            .filter(|(_, evidence)| evidence == "VERIFIED")
            .count(),
    })
}

pub fn audit_source_text_for_tests(source: &str) -> Result<(), String> {
    forbidden_native_identifiers(source)
}

pub fn parse_exploratory_for_tests(text: &str) -> Result<usize, String> {
    parse_exploratory(text).map(|m| m.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_and_hostile_numeric_sources_fail() {
        for forbidden in [
            "let value: f32 = 1.0;",
            "let score: f64 = 2.0;",
            "unsafe { operation() }",
            "serde_json::from_slice(bytes)",
            "let runtime = v8;",
            "let runtime = nodejs;",
        ] {
            assert!(audit_source_text_for_tests(forbidden).is_err());
        }
        assert!(audit_source_text_for_tests(
            "let total = 3_i128.checked_mul(27).expect(\"bounded\");"
        ).is_ok());
    }

    #[test]
    fn legacy_inventory_is_complete_and_failed() {
        let inventory = pinned_legacy().expect("pinned");
        assert_eq!(inventory.len(), 54);
        assert!(inventory.contains_key("sat/engine.py"));
        assert!(inventory.contains_key("experiments/mtp_nnest/hybrid.py"));
        assert!(inventory.contains_key(".github/workflows/bitcoin-genesis-7.yml"));
        assert!(!inventory.contains_key(ACCEPTED_WORKFLOW));
    }

    #[test]
    fn exploratory_is_pending_and_separate() {
        let exploratory = pinned_exploratory().expect("exploratory manifest parses");
        assert!(!exploratory.is_empty());
        // The research machinery really is pinned here.
        assert!(exploratory.contains_key(".github/workflows/cipc82-native.yml"));
        assert!(exploratory.contains_key("research/collective-coin/cipc89/cutset.rs"));
        // Three categories stay disjoint: no path is both legacy and exploratory, and
        // none claims the accepted workflow or a native source.
        let legacy = pinned_legacy().expect("pinned");
        for path in exploratory.keys() {
            assert!(!legacy.contains_key(path), "{path} is in both manifests");
            assert_ne!(path, ACCEPTED_WORKFLOW);
            assert!(!path.starts_with("native/src/"), "{path} claims a native source");
        }
        // Do NOT assert the production manifest stays entirely UNVERIFIED: deliberate
        // evidence certification must remain possible. The evidence axis is exercised on
        // a synthetic manifest below instead.
    }

    #[test]
    fn exploratory_evidence_axis_is_preserved_not_forced() {
        // The tier supports deliberate certification: a VERIFIED record parses and keeps
        // its value, and nothing forces every record to UNVERIFIED.
        let b1 = "0123456789abcdef0123456789abcdef01234567";
        let b2 = "89abcdef0123456789abcdef0123456789abcdef";
        let text = format!(
            "EXPLORATORY|path=research/a.rs|blob={b1}|software_status=ACCEPTANCE_PENDING|evidence=UNVERIFIED|json=0\n\
             EXPLORATORY|path=research/b.rs|blob={b2}|software_status=ACCEPTANCE_PENDING|evidence=VERIFIED|json=0"
        );
        let parsed = parse_exploratory(&text).expect("synthetic manifest parses");
        assert_eq!(parsed.get("research/a.rs").map(|(_, e)| e.as_str()), Some("UNVERIFIED"));
        assert_eq!(parsed.get("research/b.rs").map(|(_, e)| e.as_str()), Some("VERIFIED"));
    }

    #[test]
    fn exploratory_rejects_promotion_tampering_and_malformed_records() {
        // A clean pending record is accepted.
        assert_eq!(
            parse_exploratory_for_tests(
                "EXPLORATORY|path=research/x.rs|blob=0123456789abcdef0123456789abcdef01234567|software_status=ACCEPTANCE_PENDING|evidence=UNVERIFIED|json=0"
            ),
            Ok(1)
        );
        // Promotion attempt: any status other than ACCEPTANCE_PENDING is rejected.
        for status in ["ACCEPTED", "NATIVE_ACCEPTED", "FAIL_NATIVE_ACCEPTANCE", "PASS"] {
            let line = format!(
                "EXPLORATORY|path=research/x.rs|blob=0123456789abcdef0123456789abcdef01234567|software_status={status}|evidence=UNVERIFIED|json=0"
            );
            assert!(parse_exploratory_for_tests(&line).is_err(),
                    "status {status} must not be accepted into the exploratory tier");
        }
        // Bad evidence axis, short blob, non-hex blob, missing evidence, duplicate path.
        for hostile in [
            "EXPLORATORY|path=research/x.rs|blob=0123456789abcdef0123456789abcdef01234567|software_status=ACCEPTANCE_PENDING|evidence=TRUE|json=0",
            "EXPLORATORY|path=research/x.rs|blob=0123|software_status=ACCEPTANCE_PENDING|evidence=UNVERIFIED|json=0",
            "EXPLORATORY|path=research/x.rs|blob=zzzz56789abcdef0123456789abcdef01234567|software_status=ACCEPTANCE_PENDING|evidence=UNVERIFIED|json=0",
            "EXPLORATORY|path=research/x.rs|blob=0123456789abcdef0123456789abcdef01234567|software_status=ACCEPTANCE_PENDING|json=0",
            "EXPLORATORY|path=a.rs|blob=0123456789abcdef0123456789abcdef01234567|software_status=ACCEPTANCE_PENDING|evidence=UNVERIFIED|json=0\nEXPLORATORY|path=a.rs|blob=89abcdef0123456789abcdef0123456789abcdef|software_status=ACCEPTANCE_PENDING|evidence=UNVERIFIED|json=0",
        ] {
            assert!(parse_exploratory_for_tests(hostile).is_err(), "hostile record accepted: {hostile}");
        }
    }

    #[test]
    fn exploratory_rejects_duplicate_fields_and_native_or_accepted_paths() {
        let valid_blob = "0123456789abcdef0123456789abcdef01234567";
        // A record that claims a native source or the accepted workflow is rejected:
        // those belong to the certified tier, not the exploratory tier.
        for bad_path in ["native/src/solver.rs", ACCEPTED_WORKFLOW] {
            let line = format!(
                "EXPLORATORY|path={bad_path}|blob={valid_blob}|software_status=ACCEPTANCE_PENDING|evidence=UNVERIFIED|json=0"
            );
            assert!(parse_exploratory_for_tests(&line).is_err(),
                    "exploratory must not claim {bad_path}");
        }
        // Duplicated fields, including a conflicting second software_status, are rejected
        // rather than silently resolved to the first value.
        for dup in [
            format!("EXPLORATORY|path=research/x.rs|path=research/y.rs|blob={valid_blob}|software_status=ACCEPTANCE_PENDING|evidence=UNVERIFIED|json=0"),
            format!("EXPLORATORY|path=research/x.rs|blob={valid_blob}|software_status=ACCEPTANCE_PENDING|software_status=ACCEPTED|evidence=UNVERIFIED|json=0"),
            format!("EXPLORATORY|path=research/x.rs|blob={valid_blob}|blob={valid_blob}|software_status=ACCEPTANCE_PENDING|evidence=UNVERIFIED|json=0"),
        ] {
            assert!(parse_exploratory_for_tests(&dup).is_err(), "duplicate field accepted: {dup}");
        }
    }

    #[test]
    fn integer_only_scan_applies_to_exploratory_rust_too() {
        // The same mandatory scan guards both native and exploratory Rust: no exemptions.
        assert!(audit_source_text_for_tests("let w: f64 = 1.0;").is_err());
        assert!(audit_source_text_for_tests("unsafe { ptr.read() }").is_err());
        assert!(audit_source_text_for_tests("let n = 81_u64.pow(3);").is_ok());
    }
}
