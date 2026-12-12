#![forbid(unsafe_code)]
//! Exact aggregation of CIPC89 w48 cutset shard receipts.
//! Emits a global #SAT count only after all branch IDs are covered once.

use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
};

const SOURCE_ARCHIVE: &str =
    "4e4ea7ce1c32dcf9da627f807fdf7f15992d1c34db0df0d384813f58867fbee5";
const SOURCE_RUST: &str =
    "d047123abf2fe222a23d6d8bd88c6e5b2f9630ce30c6f3adf20866f7dfd1ee72";
const W48_CNF: &str =
    "7c72557c114e273d9a834b53c9079751bcc786695921900773d02cc4c3fd53d9";
const EXPECTED_SHARDS: usize = 32;
const EXPECTED_ASSIGNMENTS: usize = 32_768;
const EXPECTED_PER_SHARD: usize = EXPECTED_ASSIGNMENTS / EXPECTED_SHARDS;

type Fields = BTreeMap<String, String>;

fn fail(message: &str) -> String {
    message.to_owned()
}

fn parse_fields(line: &str, prefix: &str) -> Result<Fields, String> {
    let mut parts = line.split('|');
    if parts.next() != Some(prefix) {
        return Err(fail("wrong_record_prefix"));
    }
    let mut fields = Fields::new();
    for part in parts {
        let (key, value) = part.split_once('=').ok_or_else(|| fail("bad_field"))?;
        if key.is_empty() || value.is_empty() || fields.insert(key.to_owned(), value.to_owned()).is_some() {
            return Err(fail("empty_or_duplicate_field"));
        }
    }
    Ok(fields)
}

fn field<'a>(fields: &'a Fields, key: &str) -> Result<&'a str, String> {
    fields.get(key).map(String::as_str).ok_or_else(|| fail("missing_field"))
}

fn number(fields: &Fields, key: &str) -> Result<usize, String> {
    field(fields, key)?.parse().map_err(|_| fail("bad_integer_field"))
}

fn valid_decimal(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && (value == "0" || !value.starts_with('0'))
}

fn decimal_add(left: &str, right: &str) -> Result<String, String> {
    if !valid_decimal(left) || !valid_decimal(right) {
        return Err(fail("invalid_decimal"));
    }
    let a = left.as_bytes();
    let b = right.as_bytes();
    let mut i = a.len();
    let mut j = b.len();
    let mut carry = 0u8;
    let mut out = Vec::with_capacity(a.len().max(b.len()) + 1);
    while i > 0 || j > 0 || carry > 0 {
        let x = if i > 0 {
            i -= 1;
            a[i] - b'0'
        } else {
            0
        };
        let y = if j > 0 {
            j -= 1;
            b[j] - b'0'
        } else {
            0
        };
        let sum = x + y + carry;
        out.push(b'0' + sum % 10);
        carry = sum / 10;
    }
    out.reverse();
    String::from_utf8(out).map_err(|_| fail("decimal_encoding"))
}

fn verify_receipt_digest(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let digest_path = path.with_extension("sha256");
    let digest_text = fs::read_to_string(digest_path).map_err(|_| fail("receipt_digest_missing"))?;
    let mut parts = digest_text.split_whitespace();
    let expected = parts.next().ok_or_else(|| fail("receipt_digest_bad"))?;
    let named = parts.next().ok_or_else(|| fail("receipt_digest_bad"))?;
    if parts.next().is_some() || named != "CIPC203_W48_CIPC89_RECEIPT.hbp" {
        return Err(fail("receipt_digest_name"));
    }
    if crate_sha256(bytes) != expected {
        return Err(fail("receipt_digest_mismatch"));
    }
    Ok(())
}

fn crate_sha256(bytes: &[u8]) -> String {
    // Source-matched SHA-256 implementation already used by the native crate.
    pnp_native::sha256::hash_bytes(bytes)
}

fn find_receipts(root: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(root).map_err(|_| fail("artifact_directory_unreadable"))?;
    for entry in entries {
        let entry = entry.map_err(|_| fail("directory_entry_unreadable"))?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|_| fail("file_type_unreadable"))?;
        if kind.is_dir() {
            find_receipts(&path, out)?;
        } else if kind.is_file()
            && path.file_name().and_then(|name| name.to_str())
                == Some("CIPC203_W48_CIPC89_RECEIPT.hbp")
        {
            out.push(path);
        }
    }
    Ok(())
}

fn canonical_plan(fields: &Fields) -> Result<Vec<String>, String> {
    let keys = [
        "n", "prefix", "core", "factors", "original_width", "slice_width",
        "cut", "assignments", "work_per_slice", "cut_ids", "order",
    ];
    keys.iter().map(|key| Ok(field(fields, key)?.to_owned())).collect()
}

#[derive(Default)]
struct ShardStats {
    receipts: usize,
    slices: usize,
    max_factor_bytes: usize,
    total_slice_ns: u128,
}

fn aggregate(root: &Path) -> Result<String, String> {
    let mut receipts = Vec::new();
    find_receipts(root, &mut receipts)?;
    if receipts.len() != EXPECTED_SHARDS {
        return Err(format!("expected_32_receipts_found_{}", receipts.len()));
    }
    receipts.sort();

    let mut plan_reference: Option<Vec<String>> = None;
    let mut seen_shards = BTreeSet::new();
    let mut seen_assignments = vec![false; EXPECTED_ASSIGNMENTS];
    let mut global_total = "0".to_owned();
    let mut stats = ShardStats::default();

    for receipt_path in receipts {
        let bytes = fs::read(&receipt_path).map_err(|_| fail("receipt_unreadable"))?;
        verify_receipt_digest(&receipt_path, &bytes)?;
        let body = std::str::from_utf8(&bytes).map_err(|_| fail("receipt_not_utf8"))?;
        let lines: Vec<&str> = body.lines().collect();

        if lines.first().copied()
            != Some("CIPC203_W48_CIPC89|status=EXACT_SHARD|full_count=NOT_CLAIMED|witness=NOT_CLAIMED")
        {
            return Err(fail("wrong_receipt_status"));
        }
        if !body.contains(format!("SOURCE_ARCHIVE_SHA256={SOURCE_ARCHIVE}").as_str())
            || !body.contains(format!("SOURCE_RUST_SHA256={SOURCE_RUST}").as_str())
            || !body.contains(format!("W48_CNF_SHA256={W48_CNF}").as_str())
            || !body.contains("TARGET_WIDTH=20")
            || !body.contains("rustc 1.81.0 ")
            || !body.contains("test result: ok. 3 passed; 0 failed;")
        {
            return Err(fail("source_toolchain_tests_or_width_mismatch"));
        }

        let plan_line = lines.iter().find(|line| line.starts_with("CIPC89_PLAN|"))
            .ok_or_else(|| fail("plan_record_missing"))?;
        let plan = parse_fields(plan_line, "CIPC89_PLAN")?;
        let canonical = canonical_plan(&plan)?;
        if let Some(previous) = &plan_reference {
            if previous != &canonical {
                return Err(fail("cutset_plan_mismatch"));
            }
        } else {
            plan_reference = Some(canonical);
        }
        if number(&plan, "n")? != 3480
            || number(&plan, "prefix")? != 3432
            || number(&plan, "core")? != 48
            || number(&plan, "factors")? != 572
            || number(&plan, "original_width")? != 36
            || number(&plan, "slice_width")? != 20
            || number(&plan, "cut")? != 15
            || number(&plan, "assignments")? != EXPECTED_ASSIGNMENTS
            || number(&plan, "work_per_slice")? != 4_389_919
        {
            return Err(fail("unexpected_w48_plan"));
        }

        let shard_header = lines.iter().find(|line| line.starts_with("SHARD="))
            .ok_or_else(|| fail("shard_header_missing"))?;
        let shard: usize = shard_header.trim_start_matches("SHARD=")
            .parse().map_err(|_| fail("bad_shard_header"))?;
        let shards_header = lines.iter().find(|line| line.starts_with("SHARDS="))
            .ok_or_else(|| fail("shards_header_missing"))?;
        let shards: usize = shards_header.trim_start_matches("SHARDS=")
            .parse().map_err(|_| fail("bad_shards_header"))?;
        if shards != EXPECTED_SHARDS || shard >= EXPECTED_SHARDS || !seen_shards.insert(shard) {
            return Err(fail("duplicate_or_invalid_shard"));
        }
        if number(&plan, "shard")? != shard || number(&plan, "shards")? != EXPECTED_SHARDS {
            return Err(fail("plan_shard_mismatch"));
        }

        let mut shard_sum = "0".to_owned();
        let mut shard_slices = 0usize;
        for line in lines.iter().filter(|line| line.starts_with("CIPC89_SLICE|")) {
            let record = parse_fields(line, "CIPC89_SLICE")?;
            let id = number(&record, "id")?;
            if id >= EXPECTED_ASSIGNMENTS || id % EXPECTED_SHARDS != shard || seen_assignments[id] {
                return Err(fail("duplicate_or_misassigned_branch"));
            }
            seen_assignments[id] = true;
            let count = field(&record, "count")?;
            if !valid_decimal(count) {
                return Err(fail("invalid_slice_count"));
            }
            shard_sum = decimal_add(&shard_sum, count)?;
            shard_slices += 1;
            stats.max_factor_bytes = stats.max_factor_bytes.max(number(&record, "peak_factor_bytes")?);
            stats.total_slice_ns = stats.total_slice_ns
                .checked_add(field(&record, "elapsed_ns")?.parse::<u128>()
                    .map_err(|_| fail("bad_elapsed_ns"))?)
                .ok_or_else(|| fail("elapsed_overflow"))?;
        }

        let shard_line = lines.iter().find(|line| line.starts_with("CIPC89_SHARD|"))
            .ok_or_else(|| fail("shard_summary_missing"))?;
        let summary = parse_fields(shard_line, "CIPC89_SHARD")?;
        if number(&summary, "shard")? != shard
            || number(&summary, "shards")? != EXPECTED_SHARDS
            || number(&summary, "assignments")? != EXPECTED_ASSIGNMENTS
            || number(&summary, "completed")? != EXPECTED_PER_SHARD
            || shard_slices != EXPECTED_PER_SHARD
            || field(&summary, "count")? != shard_sum
        {
            return Err(fail("shard_internal_sum_or_coverage_mismatch"));
        }

        global_total = decimal_add(&global_total, &shard_sum)?;
        stats.receipts += 1;
        stats.slices += shard_slices;
    }

    if seen_shards.len() != EXPECTED_SHARDS
        || seen_assignments.iter().any(|&seen| !seen)
        || stats.slices != EXPECTED_ASSIGNMENTS
    {
        return Err(fail("global_branch_partition_incomplete"));
    }

    let plan = plan_reference.ok_or_else(|| fail("no_plan"))?;
    let plan_fields = [
        "n=3480", "prefix=3432", "core=48", "factors=572",
        "original_width=36", "slice_width=20", "cut=15",
        "assignments=32768", "work_per_slice=4389919",
    ].join("|");

    Ok(format!(
        "CIPC203_W48_CIPC89_GLOBAL|status=EXACT_COUNT|source_archive_sha256={SOURCE_ARCHIVE}|source_rust_sha256={SOURCE_RUST}|cnf_sha256={W48_CNF}|shards={}|branch_ids={}|target_width=20|{}|count={}|max_factor_bytes={}|total_slice_ns={}|\nplan={:?}\n",
        stats.receipts, stats.slices, plan_fields, global_total,
        stats.max_factor_bytes, stats.total_slice_ns, plan
    ))
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: cipc203-w48-aggregate ARTIFACT_ROOT");
        std::process::exit(2);
    }
    match aggregate(Path::new(&args[1])) {
        Ok(receipt) => {
            print!("{receipt}");
        }
        Err(reason) => {
            eprintln!("CIPC203_W48_AGGREGATE|status=REFUSED|reason={reason}");
            std::process::exit(3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arbitrary_length_decimal_addition_and_carries() {
        assert_eq!(decimal_add("0", "0").unwrap(), "0");
        assert_eq!(decimal_add("999", "1").unwrap(), "1000");
        assert_eq!(
            decimal_add(
                "11883987916370467184449635897356386180511565892915483038352497973997076659050403451684620045832023665671895224982590259041897648380859248548467942148902849082104430954455158067446186020319474558929580287468104953521309923914469001209129293820519776256000000000000000000000000000000000000000000",
                "11883987916370467184449635897356386180511565892915483038352497973997076659050403451684620045832023665671895224982590259041897648380859248548467942148902849082104430954455158067446186020319474558929580287468104953521309923914469001209129293820519776256000000000000000000000000000000000000000000"
            ).unwrap(),
            "23767975832740934368899271794712772361023131785830966076704995947994153318100806903369240091664047331343790449965180518083795296761718497096935884297805698164208861908910316134892372040638949117859160574936209907042619847828938002418258587641039552512000000000000000000000000000000000000000000"
        );
        assert!(decimal_add("01", "2").is_err());
        assert!(decimal_add("x", "2").is_err());
    }

    #[test]
    fn receipt_records_reject_duplicate_keys_and_wrong_prefixes() {
        assert!(parse_fields("OTHER|a=1", "CIPC89_PLAN").is_err());
        assert!(parse_fields("CIPC89_PLAN|a=1|a=2", "CIPC89_PLAN").is_err());
        assert_eq!(
            parse_fields("CIPC89_PLAN|a=1|b=2", "CIPC89_PLAN").unwrap().len(),
            2
        );
    }
}
