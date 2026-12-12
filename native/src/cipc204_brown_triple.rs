//! CIPC204: native Rust replay of the CIPC59 -> CIPC125 Brown C3 address adapter.
//! Index-only diagnostic. The authenticated SAT bank remains the payload store.
use crate::sha256::hash_bytes;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::OnceLock;

const FIXTURE: &str = include_str!("../fixtures/cipc204_cipc59_brown_triple.hbp");
const SOURCE_ARCHIVE_SHA256: &str =
    "3fce58ac77ce019f764d11a435b6e345fa272ebb8bdb8b7eff27cefd95bd7ff6";
const BANK_SHA256: &str =
    "53696c2f357df9e6a24c72b6a0ce01ed60e5ac7ce412bc03ee146953bd7c2e87";

#[derive(Clone, Debug)]
struct Row {
    slot: u8,
    orientation: u8,
    point: [u64; 3],
    n: u64,
    k: u32,
    channels: [[u64; 3]; 3],
    descriptor_sha256: String,
    packet_sha256: String,
}

fn parse_u64(s: &str) -> u64 {
    s.parse().expect("fixture integer")
}

fn parse_row(line: &str) -> Row {
    let f: Vec<&str> = line.split('|').collect();
    assert_eq!(f.len(), 19);
    assert_eq!(f[0], "R");
    let mut channels = [[0_u64; 3]; 3];
    for (i, channel) in channels.iter_mut().enumerate() {
        for (j, value) in channel.iter_mut().enumerate() {
            *value = parse_u64(f[8 + i * 3 + j]);
        }
    }
    Row {
        slot: parse_u64(f[1]) as u8,
        orientation: parse_u64(f[2]) as u8,
        point: [
            parse_u64(f[3]),
            parse_u64(f[4]),
            parse_u64(f[5]),
        ],
        n: parse_u64(f[6]),
        k: parse_u64(f[7]) as u32,
        channels,
        descriptor_sha256: f[17].to_owned(),
        packet_sha256: f[18].to_owned(),
    }
}

pub(crate) fn mod_pow(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let mut result = 1_u64;
    base %= modulus;
    while exponent != 0 {
        if exponent & 1 == 1 {
            result = ((u128::from(result) * u128::from(base)) % u128::from(modulus)) as u64;
        }
        base = ((u128::from(base) * u128::from(base)) % u128::from(modulus)) as u64;
        exponent >>= 1;
    }
    result
}

fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2_u64;
    while d <= n / d {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

pub(crate) fn channels(k: u32) -> [[u64; 2]; 3] {
    let period = 3_u64.checked_pow(k).expect("period overflow");
    let mut output = [[0_u64; 2]; 3];
    let mut found = 0_usize;
    let mut m = 1_u64;
    while found < 3 {
        let p = m.checked_mul(period).and_then(|v| v.checked_add(1))
            .expect("prime candidate overflow");
        if is_prime(p) {
            let mut h = 2_u64;
            while mod_pow(mod_pow(h, m, p), period / 3, p) == 1 {
                h += 1;
            }
            let g = mod_pow(h, m, p);
            assert_eq!(mod_pow(g, period, p), 1);
            assert_ne!(mod_pow(g, period / 3, p), 1);
            output[found] = [p, g];
            found += 1;
        }
        m += 1;
    }
    output
}

pub(crate) fn decode(y: u64, p: u64, g: u64, k: u32) -> Option<u64> {
    let period = 3_u64.checked_pow(k)?;
    if p < 3 || y == 0 || y >= p || !is_prime(p) || mod_pow(y, period, p) != 1 {
        return None;
    }
    let root = mod_pow(g, period / 3, p);
    let mut x = 0_u64;
    let mut step = 1_u64;
    for _ in 0..k {
        let exponent = (p - 1 - (x % (p - 1))) % (p - 1);
        let inverse = mod_pow(g, exponent, p);
        let u = mod_pow(
            ((u128::from(y) * u128::from(inverse)) % u128::from(p)) as u64,
            period / (3 * step),
            p,
        );
        let digit = (0..3_u64).find(|&d| mod_pow(root, d, p) == u)?;
        x = x.checked_add(digit.checked_mul(step)?)?;
        step = step.checked_mul(3)?;
    }
    (mod_pow(g, x, p) == y).then_some(x)
}

pub(crate) fn rank(point: [u64; 3]) -> u64 {
    let [a, b, _] = point;
    let n = point.iter().sum::<u64>();
    a * (n + 1) - a * a.saturating_sub(1) / 2 + b
}

pub(crate) fn unrank(n: u64, index: u64) -> Option<[u64; 3]> {
    if index >= (n + 1).checked_mul(n + 2)? / 2 {
        return None;
    }
    let (mut lo, mut hi) = (0_u64, n + 1);
    while lo + 1 < hi {
        let a = (lo + hi) / 2;
        let start = a * (n + 1) - a * a.saturating_sub(1) / 2;
        if start <= index {
            lo = a;
        } else {
            hi = a;
        }
    }
    let a = lo;
    let b = index - (a * (n + 1) - a * a.saturating_sub(1) / 2);
    Some([a, b, n - a - b])
}

fn rotate(p: [u64; 3]) -> [u64; 3] {
    [p[2], p[0], p[1]]
}

pub(crate) fn rotate_n(mut p: [u64; 3], count: usize) -> [u64; 3] {
    for _ in 0..count {
        p = rotate(p);
    }
    p
}

fn packet(row: &Row) -> [u8; 10] {
    let mut out = [0_u8; 10];
    out[0] = row.n as u8;
    out[1] = row.k as u8;
    for i in 0..3 {
        let value = row.channels[i][2] as u16;
        out[2 + 2 * i..4 + 2 * i].copy_from_slice(&value.to_be_bytes());
    }
    out[8] = row.slot;
    out[9] = row.orientation;
    out
}

fn valid_hex_digest(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

#[test]
fn authenticated_cipc59_bank_uses_brown_triple_addresses() {
    let lines: Vec<&str> = FIXTURE.lines().collect();
    assert_eq!(lines[0], "CIPC204-BROWN-TRIPLE-ADDRESS-FIXTURE-V1");
    assert_eq!(lines[1], format!("SOURCE_ARCHIVE_SHA256|{SOURCE_ARCHIVE_SHA256}"));
    assert_eq!(lines[2], format!("BANK_SHA256|{BANK_SHA256}"));

    let rows: Vec<Row> = lines[3..].iter().map(|line| parse_row(line)).collect();
    assert_eq!(rows.len(), 27);

    let mut descriptor_hashes = BTreeSet::new();
    let mut packet_hashes = BTreeSet::new();
    let mut points = BTreeSet::new();
    let mut orbits = BTreeSet::new();
    let mut orbit_counts = BTreeMap::<[u64; 3], usize>::new();
    let mut base_points = BTreeMap::<u8, [u64; 3]>::new();
    let mut packet_bytes = Vec::new();
    let mut channel_roundtrips = 0_usize;

    for row in &rows {
        assert!(row.slot < 9);
        assert!(row.orientation < 3);
        assert_eq!(row.n, row.point.iter().sum::<u64>());
        assert!(valid_hex_digest(&row.descriptor_sha256));
        assert!(valid_hex_digest(&row.packet_sha256));

        let minimum_k = (1..=10)
            .find(|&k| 3_u64.pow(k) >= (row.n + 1) * (row.n + 2) / 2)
            .expect("address depth");
        assert_eq!(row.k, minimum_k);

        let generated = channels(row.k);
        for i in 0..3 {
            assert_eq!(row.channels[i][0], generated[i][0]);
            assert_eq!(row.channels[i][1], generated[i][1]);
            let views = [
                row.point,
                rotate(row.point),
                rotate(rotate(row.point)),
            ];
            let expected = mod_pow(
                generated[i][1],
                rank(views[i]),
                generated[i][0],
            );
            assert_eq!(row.channels[i][2], expected);

            let decoded_rank = decode(
                row.channels[i][2],
                generated[i][0],
                generated[i][1],
                row.k,
            ).expect("channel decode");
            let decoded_view = unrank(row.n, decoded_rank).expect("unrank");
            assert_eq!(rotate_n(decoded_view, (3 - i) % 3), row.point);
            channel_roundtrips += 1;
        }

        if row.orientation == 0 {
            base_points.insert(row.slot, row.point);
        }
        let base = *base_points.get(&row.slot).unwrap_or(&row.point);
        assert_eq!(row.point, rotate_n(base, usize::from(row.orientation)));

        let packet = packet(row);
        assert_eq!(hash_bytes(&packet), row.packet_sha256);
        packet_hashes.insert(row.packet_sha256.clone());
        packet_bytes.push(packet.to_vec());
        descriptor_hashes.insert(row.descriptor_sha256.clone());
        points.insert(row.point);
        let orbit = *[row.point, rotate(row.point), rotate(rotate(row.point))]
            .iter().min().unwrap();
        orbits.insert(orbit);
        *orbit_counts.entry(orbit).or_insert(0) += 1;
    }

    assert_eq!(descriptor_hashes.len(), 27);
    assert_eq!(packet_hashes.len(), 27);
    assert_eq!(points.len(), 24);
    assert_eq!(orbits.len(), 8);
    assert_eq!(orbit_counts.get(&[7, 8, 11]), Some(&6));
    assert_eq!(channel_roundtrips, 81);
    assert_eq!(packet_bytes.iter().map(Vec::len).sum::<usize>(), 270);

    let mut tamper_rejections = 0_usize;
    for (packet, row) in packet_bytes.iter().zip(&rows) {
        for byte_index in 0..packet.len() {
            let mut mutant = packet.clone();
            mutant[byte_index] ^= 1;
            assert_ne!(hash_bytes(&mutant), row.packet_sha256);
            tamper_rejections += 1;
        }
    }
    assert_eq!(tamper_rejections, 270);
    assert_eq!(decode(0, 1459, 9, 6), None);
    assert_eq!(decode(1459, 1459, 9, 6), None);
    println!(
        "CIPC204_BROWN_TRIPLE|records=27|points=24|orbits=8|roundtrips={channel_roundtrips}|tamper={tamper_rejections}|PASS"
    );
}


const SOURCE_MANIFEST: &str =
    include_str!("../fixtures/cipc204_cipc59_source_bank_v1.hbp");

const ORIGINAL_BANK_JSON: &str =
    include_str!("../fixtures/cipc204_cipc58_final_bank.hbp");

#[derive(Clone, Debug, PartialEq, Eq)]
struct SourceBankEntry {
    key: String,
    clauses: Vec<Vec<i32>>,
    counts: [u32; 4],
    witnesses: [Option<u16>; 4],
}

struct JsonCursor<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> JsonCursor<'a> {
    fn new(raw: &'a str) -> Self {
        Self { bytes: raw.as_bytes(), position: 0 }
    }

    fn skip_space(&mut self) {
        while self.bytes.get(self.position).is_some_and(u8::is_ascii_whitespace) {
            self.position += 1;
        }
    }

    fn expect(&mut self, expected: u8) -> Result<(), &'static str> {
        self.skip_space();
        if self.bytes.get(self.position) != Some(&expected) {
            return Err("unexpected CIPC58 JSON token");
        }
        self.position += 1;
        Ok(())
    }

    fn consume(&mut self, expected: u8) -> bool {
        self.skip_space();
        if self.bytes.get(self.position) == Some(&expected) {
            self.position += 1;
            true
        } else {
            false
        }
    }

    fn string(&mut self) -> Result<String, &'static str> {
        self.expect(b'"')?;
        let start = self.position;
        while let Some(byte) = self.bytes.get(self.position) {
            if *byte == b'"' {
                let value = std::str::from_utf8(&self.bytes[start..self.position])
                    .map_err(|_| "invalid CIPC58 JSON string")?;
                self.position += 1;
                if value.bytes().any(|byte| byte < 0x20 || byte == b'\\') {
                    return Err("unsupported CIPC58 JSON string escape");
                }
                return Ok(value.to_owned());
            }
            if *byte < 0x20 || *byte == b'\\' {
                return Err("unsupported CIPC58 JSON string escape");
            }
            self.position += 1;
        }
        Err("unterminated CIPC58 JSON string")
    }

    fn integer(&mut self) -> Result<i32, &'static str> {
        self.skip_space();
        let start = self.position;
        if self.bytes.get(self.position) == Some(&b'-') {
            self.position += 1;
        }
        let digits = self.position;
        while self.bytes.get(self.position).is_some_and(u8::is_ascii_digit) {
            self.position += 1;
        }
        if self.position == digits {
            return Err("invalid CIPC58 JSON integer");
        }
        let raw = std::str::from_utf8(&self.bytes[start..self.position])
            .map_err(|_| "invalid CIPC58 JSON integer")?;
        raw.parse().map_err(|_| "CIPC58 JSON integer out of range")
    }

    fn nullable_witness(&mut self) -> Result<Option<u16>, &'static str> {
        self.skip_space();
        if self.bytes.get(self.position..self.position + 4) == Some(b"null") {
            self.position += 4;
            return Ok(None);
        }
        let value = self.integer()?;
        if !(0..256).contains(&value) {
            return Err("CIPC58 witness out of range");
        }
        Ok(Some(value as u16))
    }

    fn clauses(&mut self) -> Result<Vec<Vec<i32>>, &'static str> {
        self.expect(b'[')?;
        let mut clauses = Vec::new();
        if self.consume(b']') {
            return Ok(clauses);
        }
        loop {
            self.expect(b'[')?;
            let mut clause = Vec::new();
            if !self.consume(b']') {
                loop {
                    clause.push(self.integer()?);
                    if self.consume(b']') {
                        break;
                    }
                    self.expect(b',')?;
                }
            }
            clauses.push(clause);
            if self.consume(b']') {
                break;
            }
            self.expect(b',')?;
        }
        Ok(clauses)
    }

    fn u32_array4(&mut self) -> Result<[u32; 4], &'static str> {
        self.expect(b'[')?;
        let mut values = [0_u32; 4];
        for (index, value) in values.iter_mut().enumerate() {
            let parsed = self.integer()?;
            *value = u32::try_from(parsed).map_err(|_| "CIPC58 count out of range")?;
            if index != 3 {
                self.expect(b',')?;
            }
        }
        self.expect(b']')?;
        Ok(values)
    }

    fn witness_array4(&mut self) -> Result<[Option<u16>; 4], &'static str> {
        self.expect(b'[')?;
        let mut values = [None; 4];
        for (index, value) in values.iter_mut().enumerate() {
            *value = self.nullable_witness()?;
            if index != 3 {
                self.expect(b',')?;
            }
        }
        self.expect(b']')?;
        Ok(values)
    }

    fn source_entry(&mut self, key: String) -> Result<SourceBankEntry, &'static str> {
        self.expect(b'{')?;
        if self.string()? != "clauses" {
            return Err("CIPC58 field order mismatch: clauses");
        }
        self.expect(b':')?;
        let clauses = self.clauses()?;
        self.expect(b',')?;
        if self.string()? != "counts" {
            return Err("CIPC58 field order mismatch: counts");
        }
        self.expect(b':')?;
        let counts = self.u32_array4()?;
        self.expect(b',')?;
        if self.string()? != "witnesses" {
            return Err("CIPC58 field order mismatch: witnesses");
        }
        self.expect(b':')?;
        let witnesses = self.witness_array4()?;
        self.expect(b'}')?;
        Ok(SourceBankEntry { key, clauses, counts, witnesses })
    }

    fn finish(&mut self) -> Result<(), &'static str> {
        self.skip_space();
        if self.position == self.bytes.len() {
            Ok(())
        } else {
            Err("trailing CIPC58 JSON bytes")
        }
    }
}

/// Parse and authenticate the original 3,108-byte CIPC58 final_bank.json.
/// This is the source bank itself, not the derived HBP text manifest.
fn parse_cipc58_bank_bytes_with_anchor(
    raw: &str,
    expected_sha256: &str,
) -> Result<Vec<SourceBankEntry>, &'static str> {
    if hash_bytes(raw.as_bytes()) != expected_sha256 {
        return Err("original CIPC58 bank SHA-256 mismatch");
    }
    let mut cursor = JsonCursor::new(raw);
    cursor.expect(b'{')?;
    let mut entries = Vec::with_capacity(9);
    let mut previous_key: Option<String> = None;
    if !cursor.consume(b'}') {
        loop {
            let key = cursor.string()?;
            if key.len() != 64 || !valid_hex_digest(&key) {
                return Err("invalid CIPC58 descriptor key");
            }
            if previous_key.as_ref().is_some_and(|previous| previous >= &key) {
                return Err("CIPC58 bank keys are not canonical");
            }
            previous_key = Some(key.clone());
            cursor.expect(b':')?;
            let entry = cursor.source_entry(key)?;
            if entry.clauses.is_empty()
                || entry.clauses.iter().any(|clause| clause.len() != 3)
            {
                return Err("invalid CIPC58 clause shape");
            }
            if hash_bytes(canonical_clauses_json(&entry.clauses).as_bytes()) != entry.key {
                return Err("CIPC58 descriptor digest mismatch");
            }
            let (counts, witnesses) = recompute_counts_and_witnesses(&entry.clauses);
            if counts != entry.counts || witnesses != entry.witnesses {
                return Err("CIPC58 source counts or witnesses mismatch");
            }
            entries.push(entry);
            if cursor.consume(b'}') {
                break;
            }
            cursor.expect(b',')?;
        }
    }
    cursor.finish()?;
    if entries.len() != 9 {
        return Err("unexpected CIPC58 source bank size");
    }
    Ok(entries)
}

fn parse_cipc58_bank_bytes(raw: &str) -> Result<Vec<SourceBankEntry>, &'static str> {
    parse_cipc58_bank_bytes_with_anchor(raw, BANK_SHA256)
}

fn parse_original_cipc58_bank() -> Result<Vec<SourceBankEntry>, &'static str> {
    if ORIGINAL_BANK_JSON.len() != 3_108 {
        return Err("original CIPC58 bank byte length mismatch");
    }
    parse_cipc58_bank_bytes(ORIGINAL_BANK_JSON)
}

static ORIGINAL_CIPC58_BANK_CACHE: OnceLock<Result<Vec<SourceBankEntry>, &'static str>> =
    OnceLock::new();

fn authenticated_original_cipc58_bank() -> Result<&'static [SourceBankEntry], &'static str> {
    match ORIGINAL_CIPC58_BANK_CACHE.get_or_init(parse_original_cipc58_bank) {
        Ok(entries) => Ok(entries.as_slice()),
        Err(error) => Err(*error),
    }
}

fn parse_source_clauses(raw: &str) -> Vec<Vec<i32>> {
    raw.split(';')
        .map(|clause| clause.split(',').map(|v| v.parse::<i32>().expect("source literal")).collect())
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DescriptorPayload {
    clauses: Vec<Vec<i32>>,
    counts: [u32; 4],
    witnesses: [Option<u16>; 4],
    descriptor_sha256: String,
}

fn resolve_bank_address_from_source(
    address: u8,
    source_bank: &[SourceBankEntry],
    row: &Row,
) -> Result<DescriptorPayload, &'static str> {
    if address >= 27 {
        return Err("bank address out of range");
    }
    let slot = usize::from(address / 3);
    let orientation = usize::from(address % 3);
    if usize::from(row.slot) != slot || usize::from(row.orientation) != orientation {
        return Err("descriptor address metadata mismatch");
    }
    let source_entry = source_bank.get(slot).ok_or("source bank slot missing")?;
    let source_clauses = source_entry.clauses.clone();
    let source_counts = source_entry.counts;
    let source_witnesses = source_entry.witnesses;

    let clauses = normalized_image(&source_clauses, orientation);
    let (counts, first_witnesses) = recompute_counts_and_witnesses(&clauses);
    if counts != source_counts {
        return Err("transformed region counts changed");
    }
    for (region, witness) in first_witnesses.iter().enumerate() {
        if let Some(witness) = witness {
            if !assignment_satisfies(&clauses, *witness) || assignment_region(*witness) != region {
                return Err("transformed first witness invalid");
            }
        } else if counts[region] != 0 {
            return Err("missing transformed first witness");
        }
    }
    let mut mapped_witnesses = [None; 4];
    for (region, witness) in source_witnesses.iter().enumerate() {
        if let Some(witness) = witness {
            let mapped = permute_witness(*witness, orientation);
            if !assignment_satisfies(&clauses, mapped) || assignment_region(mapped) != region {
                return Err("transformed source witness invalid");
            }
            mapped_witnesses[region] = Some(mapped);
        }
    }

    let descriptor_sha256 = hash_bytes(canonical_clauses_json(&clauses).as_bytes());
    if descriptor_sha256 != row.descriptor_sha256 {
        return Err("descriptor digest mismatch");
    }
    Ok(DescriptorPayload { clauses, counts, witnesses: mapped_witnesses, descriptor_sha256 })
}

fn resolve_bank_address(address: u8) -> Result<DescriptorPayload, &'static str> {
    if address >= 27 {
        return Err("bank address out of range");
    }
    let source_bank = authenticated_original_cipc58_bank()?;
    let rows: Vec<Row> = FIXTURE.lines().skip(3).map(parse_row).collect();
    let row = rows.get(usize::from(address)).ok_or("descriptor fixture row missing")?;
    resolve_bank_address_from_source(address, source_bank, row)
}

fn canonical_clauses_json(clauses: &[Vec<i32>]) -> String {
    let mut out = String::from("[");
    for (i, clause) in clauses.iter().enumerate() {
        if i != 0 { out.push(','); }
        out.push('[');
        for (j, literal) in clause.iter().enumerate() {
            if j != 0 { out.push(','); }
            out.push_str(&literal.to_string());
        }
        out.push(']');
    }
    out.push(']');
    out
}

fn normalized_image(source: &[Vec<i32>], shift: usize) -> Vec<Vec<i32>> {
    let mut clauses: Vec<Vec<i32>> = source.iter().map(|clause| {
        let mut transformed: Vec<i32> = clause.iter().map(|literal| {
            let variable = literal.unsigned_abs() as usize;
            let mapped = if (3..=5).contains(&variable) {
                3 + (variable - 3 + shift) % 3
            } else { variable };
            (mapped as i32) * if *literal < 0 { -1 } else { 1 }
        }).collect();
        transformed.sort_by_key(|literal| literal.unsigned_abs());
        transformed
    }).collect();
    clauses.sort();
    clauses.dedup();
    clauses
}

fn parse_four_u32(raw: &str) -> [u32; 4] {
    let values: Vec<u32> = raw.split(',').map(|v| v.parse().expect("source count")).collect();
    values.try_into().expect("four source counts")
}

fn parse_four_witnesses(raw: &str) -> [Option<u16>; 4] {
    let values: Vec<Option<u16>> = raw.split(',').map(|v| {
        if v == "-" { None } else { Some(v.parse().expect("source witness")) }
    }).collect();
    values.try_into().expect("four source witnesses")
}

fn permute_witness(witness: u16, shift: usize) -> u16 {
    let mut transformed = 0_u16;
    for variable in 1..=8 {
        let mapped = if (3..=5).contains(&variable) {
            3 + (variable - 3 + shift) % 3
        } else { variable };
        if (witness >> (variable - 1)) & 1 == 1 {
            transformed |= 1 << (mapped - 1);
        }
    }
    transformed
}

fn assignment_satisfies(clauses: &[Vec<i32>], assignment: u16) -> bool {
    clauses.iter().all(|clause| clause.iter().any(|literal| {
        let variable = literal.unsigned_abs() as usize;
        let value = ((assignment >> (variable - 1)) & 1) == 1;
        value == (*literal > 0)
    }))
}

fn assignment_region(assignment: u16) -> usize {
    2 * usize::from(assignment & 1) + usize::from((assignment >> 1) & 1)
}

fn recompute_counts_and_witnesses(clauses: &[Vec<i32>]) -> ([u32; 4], [Option<u16>; 4]) {
    let mut counts = [0_u32; 4];
    let mut witnesses = [None; 4];
    for assignment in 0_u16..256 {
        if assignment_satisfies(clauses, assignment) {
            let region = assignment_region(assignment);
            counts[region] += 1;
            if witnesses[region].is_none() {
                witnesses[region] = Some(assignment);
            }
        }
    }
    (counts, witnesses)
}

#[test]
fn cipc204b_rebuilds_all_descriptor_digests_and_payloads_from_source() {
    let original_bank = parse_original_cipc58_bank().expect("authenticated original CIPC58 bank");
    assert_eq!(ORIGINAL_BANK_JSON.len(), 3_108);
    assert_eq!(hash_bytes(ORIGINAL_BANK_JSON.as_bytes()), BANK_SHA256);
    assert_eq!(original_bank.len(), 9);

    let lines: Vec<&str> = SOURCE_MANIFEST.lines().collect();
    assert_eq!(lines[0], "CIPC204-SOURCE-BANK-MANIFEST-V1");
    assert_eq!(lines[1], format!("BANK_SHA256|{BANK_SHA256}"));
    assert_eq!(lines[2], format!("SOURCE_ARCHIVE_SHA256|{SOURCE_ARCHIVE_SHA256}"));
    assert_eq!(lines[3], "VARIABLES|8");
    assert_eq!(lines[4], "GENERATOR|3,4,5");

    let fixture_rows: Vec<Row> = FIXTURE.lines().skip(3).map(parse_row).collect();
    assert_eq!(fixture_rows.len(), 27);
    let mut manifest_rows = 0_usize;
    for (slot, line) in lines[5..].iter().enumerate() {
        let fields: Vec<&str> = line.split('|').collect();
        assert_eq!(fields.len(), 4);
        let bank_key = fields[0];
        let source = parse_source_clauses(fields[1]);
        let source_counts = parse_four_u32(fields[2]);
        let source_witnesses = parse_four_witnesses(fields[3]);

        let original_entry = original_bank.get(slot).expect("original bank slot");
        assert_eq!(original_entry.key, bank_key);
        assert_eq!(original_entry.clauses, source);
        assert_eq!(original_entry.counts, source_counts);
        assert_eq!(original_entry.witnesses, source_witnesses);
        assert_eq!(hash_bytes(canonical_clauses_json(&source).as_bytes()), bank_key);
        let (recomputed_source_counts, recomputed_source_witnesses) =
            recompute_counts_and_witnesses(&source);
        assert_eq!(recomputed_source_counts, source_counts);
        assert_eq!(recomputed_source_witnesses, source_witnesses);

        let mut tampered_source = source.clone();
        tampered_source[0][0] = -tampered_source[0][0];
        assert_ne!(hash_bytes(canonical_clauses_json(&tampered_source).as_bytes()), bank_key);

        for orientation in 0..3 {
            let transformed = normalized_image(&source, orientation);
            let expected = hash_bytes(canonical_clauses_json(&transformed).as_bytes());
            let row = &fixture_rows[slot * 3 + orientation];
            assert_eq!(usize::from(row.slot), slot);
            assert_eq!(usize::from(row.orientation), orientation);
            assert_eq!(row.descriptor_sha256, expected);

            let (actual_counts, actual_witnesses) =
                recompute_counts_and_witnesses(&transformed);
            assert_eq!(actual_counts, source_counts);
            for region in 0..4 {
                if let Some(source_witness) = source_witnesses[region] {
                    let mapped = permute_witness(source_witness, orientation);
                    assert_eq!(assignment_region(mapped), region);
                    assert!(assignment_satisfies(&transformed, mapped));
                } else {
                    assert_eq!(actual_counts[region], 0);
                }
            }
            for (region, witness) in actual_witnesses.iter().enumerate() {
                if let Some(witness) = witness {
                    assert_eq!(assignment_region(*witness), region);
                    assert!(assignment_satisfies(&transformed, *witness));
                }
            }

            let swapped_orientation = (orientation + 1) % 3;
            assert_ne!(
                expected,
                fixture_rows[slot * 3 + swapped_orientation].descriptor_sha256
            );
            manifest_rows += 1;
        }
    }
    assert_eq!(lines.len() - 5, 9);
    assert_eq!(manifest_rows, 27);

    let source_clause_count: usize =
        original_bank.iter().map(|entry| entry.clauses.len()).sum();
    let mut positive_regions = 0_usize;
    let mut zero_regions = 0_usize;
    for entry in &original_bank {
        for region in 0..4 {
            if entry.counts[region] == 0 {
                assert_eq!(entry.witnesses[region], None);
                zero_regions += 1;
            } else {
                let witness = entry.witnesses[region].expect("source SAT witness");
                assert!(assignment_satisfies(&entry.clauses, witness));
                assert_eq!(assignment_region(witness), region);
                positive_regions += 1;
            }
        }
    }
    assert_eq!(source_clause_count, 206);
    assert_eq!((positive_regions, zero_regions), (26, 10));
    println!(
        "CIPC204B_ORIGINAL_BANK|raw_bytes=3108|entries=9|source_clauses={source_clause_count}|expanded_descriptors=27|expanded_clause_records={}|positive_regions={positive_regions}|zero_regions={zero_regions}|sha256={BANK_SHA256}|PASS",
        source_clause_count * 3
    );
}


const ORBIT_PACKET_HEX: &str =
    include_str!("../fixtures/cipc204_cipc59_orbit_mode1_packet.hex");
const ORBIT_PACKET_SHA256: &str =
    "9ba3895436f0631596e435e8f2fb0abea6e4d553adf8fb7f45fb6aa67affaa86";

fn decode_hex(raw: &str) -> Vec<u8> {
    let raw = raw.trim();
    assert_eq!(raw.len() % 2, 0);
    (0..raw.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&raw[i..i + 2], 16).expect("packet hex"))
        .collect()
}

struct BitReader<'a> {
    bytes: &'a [u8],
    bit_len: usize,
    position: usize,
}

impl<'a> BitReader<'a> {
    fn new(bytes: &'a [u8], bit_len: usize) -> Self {
        Self { bytes, bit_len, position: 0 }
    }

    fn get(&mut self, width: usize) -> Option<u16> {
        if self.position.checked_add(width)? > self.bit_len {
            return None;
        }
        let mut value = 0_u16;
        for _ in 0..width {
            let byte = *self.bytes.get(self.position / 8)?;
            let bit = (byte >> (7 - self.position % 8)) & 1;
            value = (value << 1) | u16::from(bit);
            self.position += 1;
        }
        Some(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DecodedRecord {
    BankAddress(u8),
    Literal {
        clauses: Vec<Vec<i32>>,
        counts: [u32; 4],
        witnesses: [Option<u16>; 4],
    },
}

fn known_descriptor_hashes() -> BTreeSet<String> {
    FIXTURE.lines().skip(3).map(parse_row)
        .map(|row| row.descriptor_sha256).collect()
}

fn decode_literal(reader: &mut BitReader<'_>, known: &BTreeSet<String>) -> Result<Vec<Vec<i32>>, &'static str> {
    let clause_count = usize::from(reader.get(6).ok_or("truncated literal clause count")?);
    let mut clauses = Vec::with_capacity(clause_count);
    for _ in 0..clause_count {
        let mut clause = Vec::with_capacity(3);
        for _ in 0..3 {
            let value = reader.get(4).ok_or("truncated literal")?;
            let variable = i32::from(value % 8 + 1);
            clause.push(if value >= 8 { -variable } else { variable });
        }
        let mut variables = BTreeSet::new();
        if clause.iter().any(|literal| !variables.insert(literal.abs())) {
            return Err("repeated variable in literal clause");
        }
        let mut canonical = clause.clone();
        canonical.sort_by_key(|literal| literal.abs());
        if clause != canonical {
            return Err("noncanonical literal order");
        }
        clauses.push(clause);
    }
    let mut canonical_clauses = clauses.clone();
    canonical_clauses.sort();
    canonical_clauses.dedup();
    if clauses != canonical_clauses {
        return Err("noncanonical literal clause set");
    }
    if known.contains(&hash_bytes(canonical_clauses_json(&clauses).as_bytes())) {
        return Err("literal duplicates a bank descriptor");
    }
    Ok(clauses)
}

fn decode_cipc59_mode1(packet: &[u8], expected_sha256: &str) -> Result<Vec<DecodedRecord>, &'static str> {
    if hash_bytes(packet) != expected_sha256 {
        return Err("packet digest mismatch");
    }
    if packet.len() < 45 || &packet[0..4] != b"C359" || packet[4] != 1 {
        return Err("invalid packet header");
    }
    if packet[5..37] != hex_digest_bytes(BANK_SHA256).ok_or("invalid bank digest")? {
        return Err("bank anchor mismatch");
    }
    let count = u32::from_be_bytes(packet[37..41].try_into().map_err(|_| "count header")?) as usize;
    let bit_len = u32::from_be_bytes(packet[41..45].try_into().map_err(|_| "bit header")?) as usize;
    let payload = &packet[45..];
    if count > 100_000 || payload.len() != bit_len.div_ceil(8) {
        return Err("invalid packet length");
    }
    if bit_len % 8 != 0 && payload.last().copied().unwrap_or(0) & ((1_u8 << (8 - bit_len % 8)) - 1) != 0 {
        return Err("nonzero padding");
    }

    let known = known_descriptor_hashes();
    let mut reader = BitReader::new(payload, bit_len);
    let mut output = Vec::with_capacity(count);
    let mut previous: Option<u8> = None;
    while output.len() < count {
        match reader.get(2).ok_or("truncated tag")? {
            0 => {
                let mut address = previous.ok_or("move without previous address")?;
                let run = usize::from(reader.get(8).ok_or("truncated run length")?) + 1;
                if output.len() + run > count {
                    return Err("run exceeds record count");
                }
                for _ in 0..run {
                    let direction = reader.get(1).ok_or("truncated move bit")?;
                    let step = if direction == 1 { 1 } else { 2 };
                    let within = usize::from(address % 3);
                    address = (3 * (usize::from(address) / 3) + (within + step) % 3) as u8;
                    output.push(DecodedRecord::BankAddress(address));
                }
                previous = Some(address);
            }
            1 => {
                let address = reader.get(5).ok_or("truncated absolute address")?;
                if address >= 27 {
                    return Err("address out of range");
                }
                let address = address as u8;
                output.push(DecodedRecord::BankAddress(address));
                previous = Some(address);
            }
            2 => {
                let clauses = decode_literal(&mut reader, &known)?;
                let (counts, witnesses) = recompute_counts_and_witnesses(&clauses);
                output.push(DecodedRecord::Literal { clauses, counts, witnesses });
                previous = None;
            }
            _ => return Err("reserved packet tag"),
        }
    }
    if reader.position != bit_len {
        return Err("trailing packet bits");
    }
    Ok(output)
}

fn hex_digest_bytes(raw: &str) -> Option<[u8; 32]> {
    if raw.len() != 64 { return None; }
    let mut output = [0_u8; 32];
    for (i, byte) in output.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&raw[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(output)
}


#[test]
fn cipc204b_rejects_source_slot_and_c3_orientation_swaps() {
    let source_bank = parse_original_cipc58_bank().expect("authenticated source bank");
    let rows: Vec<Row> = FIXTURE.lines().skip(3).map(parse_row).collect();
    assert_eq!(rows.len(), 27);

    let mut swapped_slots = source_bank.clone();
    swapped_slots.swap(0, 1);
    assert_eq!(
        resolve_bank_address_from_source(0, &swapped_slots, &rows[0]),
        Err("descriptor digest mismatch")
    );

    assert_eq!(
        resolve_bank_address_from_source(0, &source_bank, &rows[3]),
        Err("descriptor address metadata mismatch")
    );

    let mut swapped_orientation = rows[0].clone();
    swapped_orientation.orientation = 1;
    assert_eq!(
        resolve_bank_address_from_source(0, &source_bank, &swapped_orientation),
        Err("descriptor address metadata mismatch")
    );

    assert_eq!(
        resolve_bank_address_from_source(1, &source_bank, &rows[0]),
        Err("descriptor address metadata mismatch")
    );
}

#[test]
fn cipc204b_original_cipc58_bank_rejects_raw_source_tampering() {
    assert_eq!(
        parse_cipc58_bank_bytes(" "),
        Err("original CIPC58 bank SHA-256 mismatch")
    );

    let mut changed = ORIGINAL_BANK_JSON.as_bytes().to_vec();
    changed[1] ^= 1;
    let changed = std::str::from_utf8(&changed).expect("ASCII bank mutation");
    assert_eq!(
        parse_cipc58_bank_bytes(changed),
        Err("original CIPC58 bank SHA-256 mismatch")
    );

    let mut changed_field = ORIGINAL_BANK_JSON.as_bytes().to_vec();
    let needle = b"\"clauses\"";
    let position = changed_field
        .windows(needle.len())
        .position(|window| window == needle)
        .expect("clauses field");
    changed_field[position + 2] = b'X';
    let changed_field = std::str::from_utf8(&changed_field).expect("ASCII field mutation");
    assert_eq!(
        parse_cipc58_bank_bytes(changed_field),
        Err("original CIPC58 bank SHA-256 mismatch")
    );

    let duplicate_key = ORIGINAL_BANK_JSON.replacen(
        "\"231e003618b95b81b2eceb101ecee45f3db9db6df86808f843f8ae7d5691a2e8\"",
        "\"0d440c305e2fb541b4bffb35abb0a1ac6c3129aeab3068d9f01675f6b7d06dc1\"",
        1,
    );
    let duplicate_anchor = hash_bytes(duplicate_key.as_bytes());
    assert_eq!(
        parse_cipc58_bank_bytes_with_anchor(&duplicate_key, &duplicate_anchor),
        Err("CIPC58 bank keys are not canonical")
    );

    let changed_clause = ORIGINAL_BANK_JSON.replacen("[-6,7,8]", "[-6,7,7]", 1);
    let changed_clause_anchor = hash_bytes(changed_clause.as_bytes());
    assert_eq!(
        parse_cipc58_bank_bytes_with_anchor(&changed_clause, &changed_clause_anchor),
        Err("CIPC58 descriptor digest mismatch")
    );
}

#[test]
fn cipc204b_resolves_all_27_addresses_to_authenticated_clause_payloads() {
    for address in 0_u8..27 {
        let payload = resolve_bank_address(address).expect("bank address payload");
        assert!(!payload.clauses.is_empty());
        assert_eq!(payload.descriptor_sha256.len(), 64);
        for (region, witness) in payload.witnesses.iter().enumerate() {
            if let Some(assignment) = witness {
                assert!(assignment_satisfies(&payload.clauses, *assignment));
                assert_eq!(assignment_region(*assignment), region);
            } else {
                assert_eq!(payload.counts[region], 0);
            }
        }
    }
    assert_eq!(resolve_bank_address(27), Err("bank address out of range"));
}

#[test]
fn cipc204b_replays_authenticated_cipc59_packet_to_source_payload_addresses() {
    let packet = decode_hex(ORBIT_PACKET_HEX);
    let records = decode_cipc59_mode1(&packet, ORBIT_PACKET_SHA256).expect("CIPC59 mode-one decode");
    assert_eq!(records.len(), 4096);

    let fixture_rows: Vec<Row> = FIXTURE.lines().skip(3).map(parse_row).collect();
    assert_eq!(fixture_rows.len(), 27);
    let mut seen = BTreeSet::new();
    for record in records {
        let DecodedRecord::BankAddress(address) = record else {
            panic!("orbit stream unexpectedly contains a literal descriptor");
        };
        assert!(address < 27);
        let row = &fixture_rows[usize::from(address)];
        assert_eq!(row.slot, address / 3);
        assert_eq!(row.orientation, address % 3);
        assert!(valid_hex_digest(&row.descriptor_sha256));
        let payload = resolve_bank_address(address).expect("source-derived payload");
        assert_eq!(payload.descriptor_sha256, row.descriptor_sha256);
        seen.insert(address);
    }
    assert_eq!(seen.len(), 21);

    let mut corrupted = packet.clone();
    let last = corrupted.len() - 1;
    corrupted[last] ^= 0x80;
    assert_eq!(
        decode_cipc59_mode1(&corrupted, ORBIT_PACKET_SHA256),
        Err("packet digest mismatch")
    );
    assert_eq!(
        decode_cipc59_mode1(&packet, &"0".repeat(64)),
        Err("packet digest mismatch")
    );
}

const ESCAPE_PREFIX_HEX: &str =
    include_str!("../fixtures/cipc204_cipc59_escape_prefix_mode1_packet.hex");
const ESCAPE_PREFIX_SHA256: &str =
    "a24140b19c348a2bd66459553f14dbdbe7f56390b4337046ee79669144abe209";

#[test]
fn cipc204b_replays_archived_literal_escape_and_compiles_region_witnesses() {
    let packet = decode_hex(ESCAPE_PREFIX_HEX);
    let records = decode_cipc59_mode1(&packet, ESCAPE_PREFIX_SHA256)
        .expect("archived CIPC59 escape prefix");
    assert_eq!(records.len(), 10);

    let mut literal_count = 0_usize;
    for record in records {
        if let DecodedRecord::Literal { clauses, counts, witnesses } = record {
            literal_count += 1;
            assert_eq!(clauses.len(), 26);
            let (independent_counts, independent_witnesses) =
                recompute_counts_and_witnesses(&clauses);
            assert_eq!(counts, independent_counts);
            assert_eq!(witnesses, independent_witnesses);
            for (region, witness) in witnesses.iter().enumerate() {
                if let Some(assignment) = witness {
                    assert!(assignment_satisfies(&clauses, *assignment));
                    assert_eq!(assignment_region(*assignment), region);
                } else {
                    assert_eq!(counts[region], 0);
                }
            }
        }
    }
    assert_eq!(literal_count, 1);
}


// CIPC204C bounded resident payload store. This is a byte-serialized logical
// store; its serialized size is not a claim about process heap/RSS usage.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ResidentStore {
    capacity: usize,
    entries: Vec<Option<DescriptorPayload>>,
}

impl ResidentStore {
    fn new(capacity: usize) -> Result<Self, &'static str> {
        if !(1..=27).contains(&capacity) {
            return Err("invalid store capacity");
        }
        Ok(Self { capacity, entries: vec![None; capacity] })
    }

    fn validate_payload(address: u8, payload: &DescriptorPayload) -> Result<(), &'static str> {
        if address >= 27 { return Err("bank address out of range"); }
        if payload.clauses.is_empty() || payload.clauses.len() > u16::MAX as usize {
            return Err("invalid clause count");
        }
        if payload.clauses.iter().any(|c| c.len() != 3) {
            return Err("non-3-literal clause");
        }
        if hash_bytes(canonical_clauses_json(&payload.clauses).as_bytes())
            != payload.descriptor_sha256
        {
            return Err("payload digest mismatch");
        }
        let (counts, _) = recompute_counts_and_witnesses(&payload.clauses);
        if counts != payload.counts { return Err("payload counts mismatch"); }
        for (region, witness) in payload.witnesses.iter().enumerate() {
            if let Some(w) = witness {
                if !assignment_satisfies(&payload.clauses, *w)
                    || assignment_region(*w) != region
                {
                    return Err("payload witness mismatch");
                }
            } else if counts[region] != 0 {
                return Err("missing payload witness");
            }
        }
        let source_payload = resolve_bank_address(address)?;
        if source_payload != *payload {
            return Err("payload is not source-authenticated for address");
        }
        Ok(())
    }

    fn insert(&mut self, address: u8, payload: DescriptorPayload) -> Result<(), &'static str> {
        Self::validate_payload(address, &payload)?;
        let index = usize::from(address);
        if index >= self.capacity { return Err("store capacity exceeded"); }
        match &self.entries[index] {
            Some(existing) if existing == &payload => Ok(()),
            Some(_) => Err("address collision with different payload"),
            None => {
                self.entries[index] = Some(payload);
                Ok(())
            }
        }
    }

    fn get(&self, address: u8) -> Option<&DescriptorPayload> {
        self.entries.get(usize::from(address))?.as_ref()
    }

    fn len(&self) -> usize { self.entries.iter().filter(|entry| entry.is_some()).count() }

    fn export(&self) -> Result<Vec<u8>, &'static str> {
        if self.capacity > u16::MAX as usize { return Err("capacity too large"); }
        let mut out = b"C204RS01".to_vec();
        out.extend_from_slice(&hex_digest_bytes(BANK_SHA256).ok_or("invalid bank digest")?);
        out.extend_from_slice(&hex_digest_bytes(SOURCE_ARCHIVE_SHA256).ok_or("invalid source archive digest")?);
        out.extend_from_slice(&(self.capacity as u16).to_be_bytes());
        out.extend_from_slice(&(self.len() as u16).to_be_bytes());
        for (address, entry) in self.entries.iter().enumerate() {
            let Some(payload) = entry else { continue };
            Self::validate_payload(address as u8, payload)?;
            out.push(address as u8);
            out.extend_from_slice(&(payload.clauses.len() as u16).to_be_bytes());
            for clause in &payload.clauses {
                for literal in clause { out.extend_from_slice(&literal.to_be_bytes()); }
            }
            for count in payload.counts { out.extend_from_slice(&count.to_be_bytes()); }
            for witness in payload.witnesses {
                out.extend_from_slice(&witness.unwrap_or(u16::MAX).to_be_bytes());
            }
            out.extend_from_slice(&hex_digest_bytes(&payload.descriptor_sha256)
                .ok_or("invalid descriptor digest")?);
        }
        Ok(out)
    }

    fn import(bytes: &[u8]) -> Result<Self, &'static str> {
        struct Cursor<'a> { bytes: &'a [u8], pos: usize }
        impl<'a> Cursor<'a> {
            fn take(&mut self, n: usize) -> Result<&'a [u8], &'static str> {
                let end = self.pos.checked_add(n).ok_or("store offset overflow")?;
                let value = self.bytes.get(self.pos..end).ok_or("truncated store")?;
                self.pos = end;
                Ok(value)
            }
            fn u8(&mut self) -> Result<u8, &'static str> { Ok(self.take(1)?[0]) }
            fn u16(&mut self) -> Result<u16, &'static str> {
                Ok(u16::from_be_bytes(self.take(2)?.try_into().map_err(|_| "u16")?))
            }
            fn u32(&mut self) -> Result<u32, &'static str> {
                Ok(u32::from_be_bytes(self.take(4)?.try_into().map_err(|_| "u32")?))
            }
            fn i32(&mut self) -> Result<i32, &'static str> {
                Ok(i32::from_be_bytes(self.take(4)?.try_into().map_err(|_| "i32")?))
            }
        }
        let mut c = Cursor { bytes, pos: 0 };
        if c.take(8)? != b"C204RS01" { return Err("invalid store header"); }
        if c.take(32)? != hex_digest_bytes(BANK_SHA256).ok_or("invalid bank digest")? {
            return Err("store bank anchor mismatch");
        }
        if c.take(32)? != hex_digest_bytes(SOURCE_ARCHIVE_SHA256).ok_or("invalid source archive digest")? {
            return Err("store source archive anchor mismatch");
        }
        let capacity = usize::from(c.u16()?);
        let count = usize::from(c.u16()?);
        if capacity == 0 || capacity > 27 || count > capacity {
            return Err("invalid store dimensions");
        }
        let mut store = Self::new(capacity)?;
        let mut previous = None;
        for _ in 0..count {
            let address = c.u8()?;
            if previous.is_some_and(|p| address <= p) {
                return Err("noncanonical store address order");
            }
            previous = Some(address);
            let clause_count = usize::from(c.u16()?);
            if clause_count == 0 { return Err("empty stored descriptor"); }
            let mut clauses = Vec::with_capacity(clause_count);
            for _ in 0..clause_count {
                clauses.push(vec![c.i32()?, c.i32()?, c.i32()?]);
            }
            let mut counts = [0_u32; 4];
            for count in &mut counts { *count = c.u32()?; }
            let mut witnesses = [None; 4];
            for witness in &mut witnesses {
                let value = c.u16()?;
                *witness = (value != u16::MAX).then_some(value);
            }
            let mut digest = String::with_capacity(64);
            for byte in c.take(32)? {
                write!(&mut digest, "{byte:02x}").map_err(|_| "digest formatting failed")?;
            }
            let payload = DescriptorPayload { clauses, counts, witnesses, descriptor_sha256: digest };
            store.insert(address, payload)?;
        }
        if c.pos != bytes.len() { return Err("trailing store bytes"); }
        if store.len() != count { return Err("store entry count mismatch"); }
        Ok(store)
    }
}

#[test]
fn cipc204c_resident_store_exact_fill_roundtrip_and_first_overflow() {
    assert_eq!(ResidentStore::new(0), Err("invalid store capacity"));
    assert_eq!(ResidentStore::new(28), Err("invalid store capacity"));
    let mut store = ResidentStore::new(27).unwrap();
    let mut forged = resolve_bank_address(0).unwrap();
    forged.clauses[0][0] = -forged.clauses[0][0];
    let (forged_counts, forged_witnesses) = recompute_counts_and_witnesses(&forged.clauses);
    forged.counts = forged_counts;
    forged.witnesses = forged_witnesses;
    forged.descriptor_sha256 = hash_bytes(canonical_clauses_json(&forged.clauses).as_bytes());
    assert_eq!(ResidentStore::validate_payload(0, &forged),
        Err("payload is not source-authenticated for address"));

    for address in 0_u8..27 {
        let payload = resolve_bank_address(address).expect("source payload");
        store.insert(address, payload.clone()).expect("insert source payload");
        assert_eq!(store.get(address), Some(&payload));
        // Re-inserting the exact same record is idempotent.
        store.insert(address, payload).expect("idempotent duplicate");
    }
    assert_eq!(store.len(), 27);
    assert_eq!(store.insert(27, resolve_bank_address(0).unwrap()),
        Err("bank address out of range"));
    let bytes = store.export().expect("canonical export");
    let restored = ResidentStore::import(&bytes).expect("import exported store");
    assert_eq!(restored, store);
    assert_eq!(restored.export().unwrap(), bytes);
    assert_eq!(ResidentStore::new(27).unwrap().len(), 0);

    let mut overflow = ResidentStore::new(26).unwrap();
    for address in 0_u8..26 {
        overflow.insert(address, resolve_bank_address(address).unwrap()).unwrap();
    }
    let before = overflow.export().unwrap();
    assert_eq!(overflow.insert(26, resolve_bank_address(26).unwrap()),
        Err("store capacity exceeded"));
    assert_eq!(overflow.export().unwrap(), before);

    let mut tampered = bytes.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 1;
    assert!(ResidentStore::import(&tampered).is_err());
    let mut wrong_bank = bytes.clone();
    wrong_bank[8] ^= 1;
    assert_eq!(ResidentStore::import(&wrong_bank), Err("store bank anchor mismatch"));
    assert_eq!(ResidentStore::import(&bytes[..bytes.len() - 1]),
        Err("truncated store"));
    assert_eq!(bytes.len(), 9_085);
    println!("CIPC204C_RESIDENT_STORE|entries=27|serialized_bytes={}|capacity26_overflow=REJECTED|source_binding=PASS|roundtrip=PASS",
        bytes.len());
}


// CIPC204C_NATIVE_FOUR_STREAM_GENERATOR
// Rebuild the four historical CPython streams and both packet formats from
// the authenticated source manifest. This is test-only acceptance code.
#[cfg(test)]
mod cipc204c_native_four_stream_generator {
    use super::{
        decode_cipc59_mode1, hex_digest_bytes, parse_row, resolve_bank_address,
        DescriptorPayload, DecodedRecord, ResidentStore, BANK_SHA256, FIXTURE,
        SOURCE_ARCHIVE_SHA256,
    };
    use crate::cipc204_cpython_rng::PythonRandom;
    use crate::sha256::hash_bytes;
    use std::collections::{BTreeMap, BTreeSet};
    use std::fmt::Write as _;
    use std::io::Write as _;
    use std::process::Command;
    use std::time::Instant;

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum SourceRecord {
        Known(u8),
        Literal(Vec<Vec<i32>>),
    }

    #[derive(Default)]
    struct BitWriter {
        bytes: Vec<u8>,
        bit_len: usize,
    }

    impl BitWriter {
        fn put(&mut self, value: u32, width: usize) {
            assert!(width <= 32);
            assert!(width == 32 || value < (1_u32 << width));
            for shift in (0..width).rev() {
                if self.bit_len % 8 == 0 {
                    self.bytes.push(0);
                }
                let bit = ((value >> shift) & 1) as u8;
                let offset = self.bit_len % 8;
                let last = self.bytes.last_mut().expect("writer byte");
                *last |= bit << (7 - offset);
                self.bit_len += 1;
            }
        }
    }

    #[derive(Default, Debug, PartialEq, Eq)]
    struct EncodeStats {
        moves: usize,
        runs: usize,
        resets: usize,
        escapes: usize,
    }

    fn unknown_descriptors() -> Vec<Vec<Vec<i32>>> {
        (0_u8..9)
            .map(|slot| {
                let base = resolve_bank_address(slot * 3)
                    .expect("authenticated base descriptor")
                    .clauses;
                let mut clauses: Vec<Vec<i32>> = base
                    .iter()
                    .map(|clause| {
                        let mut transformed: Vec<i32> = clause
                            .iter()
                            .map(|literal| {
                                if literal.unsigned_abs() == 3 {
                                    -*literal
                                } else {
                                    *literal
                                }
                            })
                            .collect();
                        transformed.sort_by_key(|literal| literal.unsigned_abs());
                        transformed
                    })
                    .collect();
                clauses.sort();
                clauses.dedup();
                clauses
            })
            .collect()
    }


    const SOURCE_BUNDLE_MAGIC: &[u8; 8] = b"C204BD01";

    fn export_source_bundle(
        resident: &ResidentStore,
        escape: &EscapePayloadStore,
    ) -> Result<Vec<u8>, &'static str> {
        let bank_bytes = super::ORIGINAL_BANK_JSON.as_bytes();
        let resident_bytes = resident.export()?;
        let escape_bytes = escape.export()?;
        let bank_len = u32::try_from(bank_bytes.len())
            .map_err(|_| "source bundle bank too large")?;
        let resident_len = u32::try_from(resident_bytes.len())
            .map_err(|_| "source bundle resident store too large")?;
        let escape_len = u32::try_from(escape_bytes.len())
            .map_err(|_| "source bundle escape store too large")?;

        let mut out = SOURCE_BUNDLE_MAGIC.to_vec();
        out.extend_from_slice(&bank_len.to_be_bytes());
        out.extend_from_slice(&resident_len.to_be_bytes());
        out.extend_from_slice(&escape_len.to_be_bytes());
        out.extend_from_slice(bank_bytes);
        out.extend_from_slice(&resident_bytes);
        out.extend_from_slice(&escape_bytes);
        let checksum = hex_digest_bytes(&hash_bytes(&out))
            .ok_or("invalid source bundle checksum")?;
        out.extend_from_slice(&checksum);
        Ok(out)
    }

    fn import_source_bundle(
        bytes: &[u8],
    ) -> Result<
        (Vec<super::SourceBankEntry>, ResidentStore, EscapePayloadStore),
        &'static str,
    > {
        if bytes.len() < 52 {
            return Err("truncated source bundle");
        }
        if bytes.get(..8) != Some(SOURCE_BUNDLE_MAGIC.as_slice()) {
            return Err("invalid source bundle header");
        }
        let read_len = |offset: usize| -> Result<usize, &'static str> {
            let raw = bytes.get(offset..offset + 4)
                .ok_or("truncated source bundle lengths")?;
            Ok(u32::from_be_bytes(
                raw.try_into().map_err(|_| "source bundle u32 length")?,
            ) as usize)
        };
        let bank_len = read_len(8)?;
        let resident_len = read_len(12)?;
        let escape_len = read_len(16)?;
        let bank_start = 20_usize;
        let resident_start = bank_start.checked_add(bank_len)
            .ok_or("source bundle offset overflow")?;
        let escape_start = resident_start.checked_add(resident_len)
            .ok_or("source bundle offset overflow")?;
        let checksum_start = escape_start.checked_add(escape_len)
            .ok_or("source bundle offset overflow")?;
        let expected_total = checksum_start.checked_add(32)
            .ok_or("source bundle offset overflow")?;
        if expected_total != bytes.len() {
            return Err("source bundle length mismatch");
        }

        let mut checksum_hex = String::with_capacity(64);
        for byte in bytes.get(checksum_start..)
            .ok_or("truncated source bundle checksum")?
        {
            write!(&mut checksum_hex, "{byte:02x}")
                .map_err(|_| "source bundle checksum formatting failed")?;
        }
        if hash_bytes(&bytes[..checksum_start]) != checksum_hex {
            return Err("source bundle checksum mismatch");
        }

        let bank_raw = std::str::from_utf8(
            bytes.get(bank_start..resident_start)
                .ok_or("source bundle bank range")?,
        ).map_err(|_| "source bundle bank is not UTF-8")?;
        if bank_raw.len() != 3_108 {
            return Err("source bundle bank byte length mismatch");
        }
        let source_bank = super::parse_cipc58_bank_bytes_with_anchor(
            bank_raw,
            super::BANK_SHA256,
        )?;
        let resident = ResidentStore::import(
            bytes.get(resident_start..escape_start)
                .ok_or("source bundle resident range")?,
        )?;
        let escape = EscapePayloadStore::import(
            bytes.get(escape_start..checksum_start)
                .ok_or("source bundle escape range")?,
        )?;
        if resident.capacity != 27 || resident.len() != 27 {
            return Err("source bundle resident inventory mismatch");
        }
        if escape.capacity != 9 || escape.len() != 9 {
            return Err("source bundle escape inventory mismatch");
        }

        let rows: Vec<super::Row> = super::FIXTURE.lines()
            .skip(3).map(super::parse_row).collect();
        if rows.len() != 27 {
            return Err("source bundle address fixture mismatch");
        }
        for address in 0_u8..27 {
            let expected = super::resolve_bank_address_from_source(
                address,
                &source_bank,
                &rows[usize::from(address)],
            )?;
            if resident.get(address) != Some(&expected) {
                return Err("source bundle resident payload mismatch");
            }
        }
        for source_slot in 0_u8..9 {
            let expected = derive_escape_payload(source_slot)?;
            if escape.get(source_slot) != Some(&expected) {
                return Err("source bundle escape payload mismatch");
            }
        }
        Ok((source_bank, resident, escape))
    }

    #[test]
    fn cipc204c_source_bundle_roundtrips_all_36_authenticated_payloads() {
        let mut resident = ResidentStore::new(27).expect("27-entry resident store");
        for address in 0_u8..27 {
            resident.insert(
                address,
                super::resolve_bank_address(address).expect("source bank payload"),
            ).expect("resident insert");
        }

        let mut escape = EscapePayloadStore::new(9).expect("nine-entry escape store");
        for source_slot in 0_u8..9 {
            escape.insert(
                source_slot,
                derive_escape_payload(source_slot).expect("source escape payload"),
            ).expect("escape insert");
        }

        let bytes = export_source_bundle(&resident, &escape).expect("source bundle export");
        assert_eq!(bytes.len(), 15_612);
        if let Some(path) = std::env::var_os("CIPC204C_BUNDLE_OUTPUT") {
            std::fs::write(path, &bytes).expect("write CIPC204C source bundle artifact");
        }
        let digest = hash_bytes(&bytes);
        let (source_bank, restored_resident, restored_escape) =
            import_source_bundle(&bytes).expect("source bundle import");
        assert_eq!(source_bank.len(), 9);
        assert_eq!(restored_resident, resident);
        assert_eq!(restored_escape, escape);
        assert_eq!(
            export_source_bundle(&restored_resident, &restored_escape).unwrap(),
            bytes
        );
        println!(
            "CIPC204C_SOURCE_BUNDLE|bank_bytes=3108|resident_bytes=9085|escape_bytes=3367|descriptors=36|clause_records=824|bundle_bytes={}|sha256={digest}|roundtrip=PASS",
            bytes.len()
        );

        let mut bad_checksum = bytes.clone();
        let last = bad_checksum.len() - 1;
        bad_checksum[last] ^= 1;
        assert_eq!(
            import_source_bundle(&bad_checksum),
            Err("source bundle checksum mismatch")
        );
        assert_eq!(
            import_source_bundle(&bytes[..bytes.len() - 1]),
            Err("source bundle length mismatch")
        );

        let mut bad_magic = bytes.clone();
        bad_magic[0] ^= 1;
        assert_eq!(
            import_source_bundle(&bad_magic),
            Err("invalid source bundle header")
        );

        let mut bad_bank = bytes.clone();
        bad_bank[20 + 1] ^= 1;
        let bank_end = 20 + 3_108;
        let bad_bank_checksum = hex_digest_bytes(
            &hash_bytes(&bad_bank[..bank_end + 9_085 + 3_367]),
        ).unwrap();
        let checksum_start = bad_bank.len() - 32;
        bad_bank[checksum_start..].copy_from_slice(&bad_bank_checksum);
        assert_eq!(
            import_source_bundle(&bad_bank),
            Err("original CIPC58 bank SHA-256 mismatch")
        );

        let resident_start = 20 + 3_108;
        let mut bad_resident_anchor = bytes.clone();
        bad_resident_anchor[resident_start + 8] ^= 1;
        let checksum_start = bad_resident_anchor.len() - 32;
        let checksum = hex_digest_bytes(
            &hash_bytes(&bad_resident_anchor[..checksum_start]),
        ).unwrap();
        bad_resident_anchor[checksum_start..].copy_from_slice(&checksum);
        assert_eq!(
            import_source_bundle(&bad_resident_anchor),
            Err("store bank anchor mismatch")
        );

        let escape_start = resident_start + 9_085;
        let mut bad_escape_anchor = bytes.clone();
        bad_escape_anchor[escape_start + 8] ^= 1;
        let checksum_start = bad_escape_anchor.len() - 32;
        let checksum = hex_digest_bytes(
            &hash_bytes(&bad_escape_anchor[..checksum_start]),
        ).unwrap();
        bad_escape_anchor[checksum_start..].copy_from_slice(&checksum);
        assert_eq!(
            import_source_bundle(&bad_escape_anchor),
            Err("escape store bank anchor mismatch")
        );
    }

    fn escape_descriptor_catalog() -> BTreeMap<Vec<Vec<i32>>, (u8, String)> {
        let mut catalog = BTreeMap::new();
        for (source_slot, clauses) in unknown_descriptors().into_iter().enumerate() {
            let digest = hash_bytes(super::canonical_clauses_json(&clauses).as_bytes());
            assert!(catalog.insert(clauses, (source_slot as u8, digest)).is_none());
        }
        catalog
    }


    fn derive_escape_payload(source_slot: u8) -> Result<DescriptorPayload, &'static str> {
        if source_slot >= 9 {
            return Err("escape source slot out of range");
        }
        let base = resolve_bank_address(source_slot * 3)?;
        let mut clauses: Vec<Vec<i32>> = base
            .clauses
            .iter()
            .map(|clause| {
                let mut transformed: Vec<i32> = clause
                    .iter()
                    .map(|literal| {
                        if literal.unsigned_abs() == 3 {
                            -*literal
                        } else {
                            *literal
                        }
                    })
                    .collect();
                transformed.sort_by_key(|literal| literal.unsigned_abs());
                transformed
            })
            .collect();
        clauses.sort();
        clauses.dedup();
        let (counts, witnesses) = super::recompute_counts_and_witnesses(&clauses);
        let descriptor_sha256 =
            hash_bytes(super::canonical_clauses_json(&clauses).as_bytes());
        Ok(DescriptorPayload {
            clauses,
            counts,
            witnesses,
            descriptor_sha256,
        })
    }

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct EscapePayloadStore {
        capacity: usize,
        entries: Vec<Option<DescriptorPayload>>,
    }

    impl EscapePayloadStore {
        fn new(capacity: usize) -> Result<Self, &'static str> {
            if !(1..=9).contains(&capacity) {
                return Err("invalid escape store capacity");
            }
            Ok(Self {
                capacity,
                entries: vec![None; capacity],
            })
        }

        fn insert(
            &mut self,
            source_slot: u8,
            payload: DescriptorPayload,
        ) -> Result<(), &'static str> {
            if source_slot >= 9 {
                return Err("escape source slot out of range");
            }
            let index = usize::from(source_slot);
            if index >= self.capacity {
                return Err("escape store capacity exceeded");
            }
            if derive_escape_payload(source_slot)? != payload {
                return Err("escape payload is not source-derived");
            }
            match &self.entries[index] {
                Some(existing) if existing == &payload => Ok(()),
                Some(_) => Err("escape source slot collision"),
                None => {
                    self.entries[index] = Some(payload);
                    Ok(())
                }
            }
        }

        fn get(&self, source_slot: u8) -> Option<&DescriptorPayload> {
            self.entries.get(usize::from(source_slot))?.as_ref()
        }

        fn len(&self) -> usize {
            self.entries.iter().filter(|entry| entry.is_some()).count()
        }

        fn export(&self) -> Result<Vec<u8>, &'static str> {
            let mut out = b"C204ES01".to_vec();
            out.extend_from_slice(
                &hex_digest_bytes(BANK_SHA256).ok_or("invalid bank digest")?,
            );
            out.extend_from_slice(
                &hex_digest_bytes(SOURCE_ARCHIVE_SHA256)
                    .ok_or("invalid source archive digest")?,
            );
            out.extend_from_slice(&(self.capacity as u16).to_be_bytes());
            out.extend_from_slice(&(self.len() as u16).to_be_bytes());
            for (source_slot, entry) in self.entries.iter().enumerate() {
                let Some(payload) = entry else { continue };
                let base = resolve_bank_address((source_slot as u8) * 3)?;
                if derive_escape_payload(source_slot as u8)? != *payload {
                    return Err("escape payload is not source-derived");
                }
                out.push(source_slot as u8);
                out.extend_from_slice(
                    &hex_digest_bytes(&base.descriptor_sha256)
                        .ok_or("invalid base descriptor digest")?,
                );
                out.extend_from_slice(&(payload.clauses.len() as u16).to_be_bytes());
                for clause in &payload.clauses {
                    if clause.len() != 3 {
                        return Err("invalid escape clause shape");
                    }
                    for literal in clause {
                        out.extend_from_slice(&literal.to_be_bytes());
                    }
                }
                for count in payload.counts {
                    out.extend_from_slice(&count.to_be_bytes());
                }
                for witness in payload.witnesses {
                    out.extend_from_slice(&witness.unwrap_or(u16::MAX).to_be_bytes());
                }
                out.extend_from_slice(
                    &hex_digest_bytes(&payload.descriptor_sha256)
                        .ok_or("invalid escape descriptor digest")?,
                );
            }
            Ok(out)
        }

        fn import(bytes: &[u8]) -> Result<Self, &'static str> {
            struct Cursor<'a> {
                bytes: &'a [u8],
                position: usize,
            }
            impl<'a> Cursor<'a> {
                fn take(&mut self, size: usize) -> Result<&'a [u8], &'static str> {
                    let end = self.position.checked_add(size)
                        .ok_or("escape store offset overflow")?;
                    let value = self.bytes.get(self.position..end)
                        .ok_or("truncated escape store")?;
                    self.position = end;
                    Ok(value)
                }

                fn u8(&mut self) -> Result<u8, &'static str> {
                    Ok(self.take(1)?[0])
                }

                fn u16(&mut self) -> Result<u16, &'static str> {
                    Ok(u16::from_be_bytes(
                        self.take(2)?.try_into().map_err(|_| "escape store u16")?,
                    ))
                }

                fn u32(&mut self) -> Result<u32, &'static str> {
                    Ok(u32::from_be_bytes(
                        self.take(4)?.try_into().map_err(|_| "escape store u32")?,
                    ))
                }

                fn i32(&mut self) -> Result<i32, &'static str> {
                    Ok(i32::from_be_bytes(
                        self.take(4)?.try_into().map_err(|_| "escape store i32")?,
                    ))
                }
            }

            fn digest_hex(raw: &[u8]) -> Result<String, &'static str> {
                if raw.len() != 32 {
                    return Err("invalid escape digest length");
                }
                let mut digest = String::with_capacity(64);
                for byte in raw {
                    write!(&mut digest, "{byte:02x}")
                        .map_err(|_| "escape digest formatting failed")?;
                }
                Ok(digest)
            }

            let mut cursor = Cursor {
                bytes,
                position: 0,
            };
            if cursor.take(8)? != b"C204ES01" {
                return Err("invalid escape store header");
            }
            if cursor.take(32)?
                != hex_digest_bytes(BANK_SHA256).ok_or("invalid bank digest")?
            {
                return Err("escape store bank anchor mismatch");
            }
            if cursor.take(32)?
                != hex_digest_bytes(SOURCE_ARCHIVE_SHA256)
                    .ok_or("invalid source archive digest")?
            {
                return Err("escape store source archive anchor mismatch");
            }
            let capacity = usize::from(cursor.u16()?);
            let count = usize::from(cursor.u16()?);
            if capacity == 0 || capacity > 9 || count > capacity {
                return Err("invalid escape store dimensions");
            }
            let mut store = Self::new(capacity)?;
            let mut previous_slot = None;
            for _ in 0..count {
                let source_slot = cursor.u8()?;
                if previous_slot.is_some_and(|previous| source_slot <= previous) {
                    return Err("noncanonical escape source-slot order");
                }
                previous_slot = Some(source_slot);
                if source_slot >= 9 || usize::from(source_slot) >= capacity {
                    return Err("escape source slot out of capacity");
                }
                let base_digest = digest_hex(cursor.take(32)?)?;
                let base = resolve_bank_address(source_slot * 3)?;
                if base_digest != base.descriptor_sha256 {
                    return Err("escape store base descriptor mismatch");
                }
                let clause_count = usize::from(cursor.u16()?);
                if clause_count == 0 || clause_count > u16::MAX as usize {
                    return Err("invalid escape clause count");
                }
                let mut clauses = Vec::with_capacity(clause_count);
                for _ in 0..clause_count {
                    clauses.push(vec![cursor.i32()?, cursor.i32()?, cursor.i32()?]);
                }
                let mut counts = [0_u32; 4];
                for count in &mut counts {
                    *count = cursor.u32()?;
                }
                let mut witnesses = [None; 4];
                for witness in &mut witnesses {
                    let value = cursor.u16()?;
                    *witness = (value != u16::MAX).then_some(value);
                }
                let descriptor_sha256 = digest_hex(cursor.take(32)?)?;
                store.insert(
                    source_slot,
                    DescriptorPayload {
                        clauses,
                        counts,
                        witnesses,
                        descriptor_sha256,
                    },
                )?;
            }
            if cursor.position != bytes.len() {
                return Err("trailing escape store bytes");
            }
            if store.len() != count {
                return Err("escape store entry count mismatch");
            }
            Ok(store)
        }
    }


    #[test]
    fn cipc204c_escape_payload_store_roundtrips_nine_source_derived_literals() {
        assert_eq!(EscapePayloadStore::new(0), Err("invalid escape store capacity"));
        assert_eq!(EscapePayloadStore::new(10), Err("invalid escape store capacity"));
        let mut empty = EscapePayloadStore::new(9).expect("empty escape store");
        assert_eq!(empty.len(), 0);
        for source_slot in 0_u8..9 {
            assert_eq!(empty.get(source_slot), None);
        }
        assert_eq!(
            empty.insert(9, derive_escape_payload(0).expect("valid payload")),
            Err("escape source slot out of range")
        );

        let mut store = EscapePayloadStore::new(9).expect("nine-entry escape store");
        let mut total_clauses = 0_usize;
        for source_slot in 0_u8..9 {
            let payload = derive_escape_payload(source_slot).expect("source-derived escape");
            total_clauses += payload.clauses.len();
            store.insert(source_slot, payload.clone()).expect("insert escape payload");
            assert_eq!(store.get(source_slot), Some(&payload));
            store.insert(source_slot, payload).expect("idempotent escape insertion");
        }
        assert_eq!(store.len(), 9);
        assert_eq!(total_clauses, 206);

        let bytes = store.export().expect("canonical escape store export");
        assert_eq!(bytes.len(), 3_367);
        let restored = EscapePayloadStore::import(&bytes)
            .expect("source-authenticated escape store restore");
        assert_eq!(restored, store);
        assert_eq!(restored.export().expect("restored export"), bytes);

        for source_slot in 0_u8..9 {
            let payload = restored.get(source_slot).expect("restored escape payload");
            assert_eq!(
                payload,
                &derive_escape_payload(source_slot).expect("independent source re-derive")
            );
        }

        let mut overflow = EscapePayloadStore::new(8).expect("eight-entry escape store");
        for source_slot in 0_u8..8 {
            let payload = derive_escape_payload(source_slot).unwrap();
            overflow.insert(source_slot, payload).unwrap();
        }
        let before = overflow.export().unwrap();
        assert_eq!(
            overflow.insert(8, derive_escape_payload(8).unwrap()),
            Err("escape store capacity exceeded")
        );
        assert_eq!(overflow.export().unwrap(), before);

        let mut wrong_bank = bytes.clone();
        wrong_bank[8] ^= 1;
        assert_eq!(
            EscapePayloadStore::import(&wrong_bank),
            Err("escape store bank anchor mismatch")
        );
        let mut wrong_archive = bytes.clone();
        wrong_archive[40] ^= 1;
        assert_eq!(
            EscapePayloadStore::import(&wrong_archive),
            Err("escape store source archive anchor mismatch")
        );
        let mut wrong_base_descriptor = bytes.clone();
        wrong_base_descriptor[77] ^= 1;
        assert_eq!(
            EscapePayloadStore::import(&wrong_base_descriptor),
            Err("escape store base descriptor mismatch")
        );
        let mut bad_payload = bytes.clone();
        let last = bad_payload.len() - 1;
        bad_payload[last] ^= 1;
        assert_eq!(
            EscapePayloadStore::import(&bad_payload),
            Err("escape payload is not source-derived")
        );
        let mut serialized_position = 76_usize;
        let mut source_slot_offsets = Vec::with_capacity(9);
        for _ in 0..9 {
            source_slot_offsets.push(serialized_position);
            serialized_position += 1 + 32;
            let clause_count = usize::from(u16::from_be_bytes(
                bytes[serialized_position..serialized_position + 2]
                    .try_into().expect("serialized clause count"),
            ));
            serialized_position += 2 + clause_count * 12 + 16 + 8 + 32;
        }
        source_slot_offsets.push(serialized_position);
        assert_eq!(serialized_position, bytes.len());
        assert_eq!(bytes[source_slot_offsets[0]], 0);
        assert_eq!(bytes[source_slot_offsets[1]], 1);

        let mut duplicate_source_slot = bytes.clone();
        duplicate_source_slot[source_slot_offsets[1]] = 0;
        assert_eq!(
            EscapePayloadStore::import(&duplicate_source_slot),
            Err("noncanonical escape source-slot order")
        );

        let mut out_of_order_source_slot = bytes[..source_slot_offsets[1]].to_vec();
        out_of_order_source_slot.extend_from_slice(
            &bytes[source_slot_offsets[2]..source_slot_offsets[3]],
        );
        out_of_order_source_slot.extend_from_slice(
            &bytes[source_slot_offsets[1]..source_slot_offsets[2]],
        );
        out_of_order_source_slot.extend_from_slice(
            &bytes[source_slot_offsets[3]..],
        );
        assert_eq!(
            EscapePayloadStore::import(&out_of_order_source_slot),
            Err("noncanonical escape source-slot order")
        );

        let mut incorrect_dimensions = bytes.clone();
        incorrect_dimensions[74..76].copy_from_slice(&8_u16.to_be_bytes());
        assert_eq!(
            EscapePayloadStore::import(&incorrect_dimensions),
            Err("trailing escape store bytes")
        );

        assert_eq!(
            EscapePayloadStore::import(&bytes[..bytes.len() - 1]),
            Err("truncated escape store")
        );

        println!(
            "CIPC204C_ESCAPE_STORE|entries=9|source_clauses={total_clauses}|serialized_bytes={}|capacity8_overflow=REJECTED|source_binding=PASS|roundtrip=PASS",
            bytes.len()
        );
    }

    fn generate_streams() -> Vec<(&'static str, Vec<SourceRecord>)> {
        let mut known = BTreeMap::<Vec<Vec<i32>>, u8>::new();
        for address in 0_u8..27 {
            let payload = resolve_bank_address(address)
                .expect("authenticated source descriptor");
            assert!(known.insert(payload.clauses, address).is_none());
        }
        let unknown = unknown_descriptors();
        assert_eq!(unknown.len(), 9);
        assert!(unknown.iter().all(|clauses| !known.contains_key(clauses)));

        let mut rng = PythonRandom::from_u64(590_043_046_721);
        let mut streams = Vec::with_capacity(4);
        for name in ["orbit", "mixed", "random", "escape"] {
            let mut sequence = Vec::with_capacity(4096);
            let mut address = rng.randbelow(27) as u8;
            for index in 0..4096 {
                // Preserve the original Python short-circuit call order.
                if name == "escape" && rng.randbelow(10) == 0 {
                    let selected = rng.choice_index(9) as usize;
                    sequence.push(SourceRecord::Literal(unknown[selected].clone()));
                    continue;
                }

                let reset = name == "random"
                    || (name == "mixed" && rng.randbelow(4) == 0)
                    || (name == "escape" && rng.randbelow(8) == 0)
                    || (name == "orbit" && index % 512 == 0);

                if reset {
                    address = rng.randbelow(27) as u8;
                } else {
                    // Python choice((1, 2)): choose an index with _randbelow(2).
                    let step = rng.choice_index(2) as u8 + 1;
                    address = 3 * (address / 3) + (address % 3 + step) % 3;
                }
                sequence.push(SourceRecord::Known(address));
            }
            assert_eq!(sequence.len(), 4096);
            streams.push((name, sequence));
        }
        streams
    }

    fn write_literal(writer: &mut BitWriter, clauses: &[Vec<i32>]) {
        assert!(clauses.len() < 64);
        writer.put(clauses.len() as u32, 6);
        for clause in clauses {
            assert_eq!(clause.len(), 3);
            for literal in clause {
                let value = literal.unsigned_abs() - 1
                    + if *literal < 0 { 8 } else { 0 };
                writer.put(value, 4);
            }
        }
    }

    fn is_move(previous: Option<u8>, current: Option<u8>) -> bool {
        matches!((previous, current), (Some(a), Some(b)) if a / 3 == b / 3 && a != b)
    }

    // Independent bitset oracle for literal descriptors. This deliberately
    // does not call the decoder's assignment_satisfies/count routine.
    fn independent_bitset_counts_and_witnesses(
        clauses: &[Vec<i32>],
    ) -> ([u32; 4], [Option<u16>; 4]) {
        let mut variable_masks = [[0_u64; 4]; 8];
        for assignment in 0_usize..256 {
            for (variable, mask) in variable_masks.iter_mut().enumerate() {
                if (assignment >> variable) & 1 == 1 {
                    mask[assignment / 64] |= 1_u64 << (assignment % 64);
                }
            }
        }

        let mut satisfying = [u64::MAX; 4];
        for clause in clauses {
            let mut clause_mask = [0_u64; 4];
            for literal in clause {
                let variable = literal.unsigned_abs() as usize - 1;
                for (word, mask) in clause_mask.iter_mut().enumerate() {
                    let literal_mask = if *literal > 0 {
                        variable_masks[variable][word]
                    } else {
                        !variable_masks[variable][word]
                    };
                    *mask |= literal_mask;
                }
            }
            for (combined, clause_word) in satisfying.iter_mut().zip(clause_mask) {
                *combined &= clause_word;
            }
        }

        let mut counts = [0_u32; 4];
        let mut witnesses = [None; 4];
        for assignment in 0_usize..256 {
            let present = satisfying[assignment / 64]
                & (1_u64 << (assignment % 64)) != 0;
            if present {
                let region = 2 * (assignment & 1) + ((assignment >> 1) & 1);
                counts[region] += 1;
                if witnesses[region].is_none() {
                    witnesses[region] = Some(assignment as u16);
                }
            }
        }
        (counts, witnesses)
    }

    fn independent_witness_satisfies(clauses: &[Vec<i32>], assignment: u16) -> bool {
        clauses.iter().all(|clause| {
            clause.iter().any(|literal| {
                let bit = (assignment & (1_u16 << (literal.unsigned_abs() - 1))) != 0;
                if *literal > 0 { bit } else { !bit }
            })
        })
    }


    fn encode_packet(sequence: &[SourceRecord], mode: u8) -> (Vec<u8>, EncodeStats) {
        assert!(mode <= 1);
        let mut writer = BitWriter::default();
        let mut stats = EncodeStats::default();
        let mut previous = None;
        let mut index = 0_usize;

        while index < sequence.len() {
            match &sequence[index] {
                SourceRecord::Literal(clauses) => {
                    if mode == 0 {
                        writer.put(27, 5);
                    } else {
                        writer.put(2, 2);
                    }
                    write_literal(&mut writer, clauses);
                    stats.escapes += 1;
                    previous = None;
                    index += 1;
                }
                SourceRecord::Known(address) => {
                    if mode == 1 && is_move(previous, Some(*address)) {
                        let mut directions = Vec::with_capacity(256);
                        while index < sequence.len()
                            && directions.len() < 256
                            && matches!(&sequence[index], SourceRecord::Known(_))
                        {
                            let SourceRecord::Known(next) = &sequence[index] else {
                                unreachable!()
                            };
                            let next = *next;
                            if !is_move(previous, Some(next)) {
                                break;
                            }
                            let before = previous.expect("move predecessor");
                            directions.push(if (next + 3 - before) % 3 == 1 { 1 } else { 0 });
                            previous = Some(next);
                            index += 1;
                        }
                        assert!(!directions.is_empty());
                        writer.put(0, 2);
                        writer.put((directions.len() - 1) as u32, 8);
                        for direction in &directions {
                            writer.put(*direction, 1);
                        }
                        stats.moves += directions.len();
                        stats.runs += 1;
                    } else {
                        if mode == 1 {
                            writer.put(1, 2);
                        }
                        writer.put(u32::from(*address), 5);
                        previous = Some(*address);
                        stats.resets += 1;
                        index += 1;
                    }
                }
            }
        }

        let mut packet = b"C359".to_vec();
        packet.push(mode);
        packet.extend_from_slice(&hex_digest_bytes(BANK_SHA256).expect("bank digest"));
        packet.extend_from_slice(&(sequence.len() as u32).to_be_bytes());
        packet.extend_from_slice(&(writer.bit_len as u32).to_be_bytes());
        packet.extend_from_slice(&writer.bytes);
        (packet, stats)
    }

    const PACKET_ANCHORS: [(&str, u8, usize, &str); 8] = [
        ("orbit", 0, 2605, "73a4f1a174976ae748d56c3d392001ed64bedaee4b6dba087ff20368d87935c6"),
        ("orbit", 1, 583, "9ba3895436f0631596e435e8f2fb0abea6e4d553adf8fb7f45fb6aa67affaa86"),
        ("mixed", 0, 2605, "7c54419bafe16b73cb5213fe3f78446cdc20081160c19e7ae81da7058169fd0b"),
        ("mixed", 1, 2195, "a05e7ef456c98492a1e19a85487cc9035757d3e48bbb1a6daef4b4ad5d2fa9bc"),
        ("random", 0, 2605, "f6a2ac1be4d619abd6fe6930980e49c901ce6f7d7da55a17e1bf7a2280d0cc48"),
        ("random", 1, 3750, "441958157ff23fd061618dd9e618e1f40bb6852111966e502883e5e80949b1aa"),
        ("escape", 0, 16909, "069297a74b20d10fcdae8638bbb72404fcb956e0a9af418da0449a2b59bf6485"),
        ("escape", 1, 16205, "5f858419bbee79f6d2d7832857ce0579d923499c1a25887da7b1926472330748"),
    ];

    #[test]
    fn cipc204c_regenerates_all_eight_packets_and_replays_each_mode_one_record() {
        let streams = generate_streams();
        assert_eq!(streams.len(), 4);

        // Populate the real bounded payload store before replay, then require
        // each decoded address to retrieve its source-authenticated clause body.
        let mut resident = ResidentStore::new(27).expect("27-entry resident store");
        for address in 0_u8..27 {
            let payload = resolve_bank_address(address).expect("source payload");
            resident.insert(address, payload).expect("resident source insert");
        }
        assert_eq!(resident.len(), 27);
        let resident_bytes = resident.export().expect("canonical resident-store export");
        let resident = ResidentStore::import(&resident_bytes)
            .expect("source-authenticated resident-store restoration");
        assert_eq!(resident.len(), 27);
        let fixture_rows: Vec<_> = FIXTURE.lines().skip(3).map(parse_row).collect();
        assert_eq!(fixture_rows.len(), 27);

        let escape_catalog = escape_descriptor_catalog();
        assert_eq!(escape_catalog.len(), 9);

        let mut escape_store = EscapePayloadStore::new(9)
            .expect("nine-entry literal escape payload store");
        for source_slot in 0_u8..9 {
            let payload = derive_escape_payload(source_slot)
                .expect("source-derived literal escape payload");
            let catalog_binding = escape_catalog
                .get(&payload.clauses)
                .expect("escaped payload in reference catalog");
            assert_eq!(catalog_binding.0, source_slot);
            assert_eq!(catalog_binding.1, payload.descriptor_sha256);
            escape_store.insert(source_slot, payload)
                .expect("insert source-derived escaped payload");
        }
        assert_eq!(escape_store.len(), 9);
        let escape_store_bytes = escape_store.export()
            .expect("canonical literal escape store export");
        assert_eq!(escape_store_bytes.len(), 3_367);
        let escape_store = EscapePayloadStore::import(&escape_store_bytes)
            .expect("source-authenticated literal escape store restoration");
        assert_eq!(escape_store.len(), 9);

        let mut known_descriptor_digests = BTreeSet::new();
        for address in 0_u8..27 {
            let payload = resolve_bank_address(address).expect("known source descriptor");
            assert!(known_descriptor_digests.insert(payload.descriptor_sha256));
        }

        let mut literal_reference = BTreeMap::new();
        let mut referenced_escape_digests = BTreeSet::new();
        for (_, sequence) in &streams {
            for record in sequence {
                if let SourceRecord::Literal(clauses) = record {
                    let (_, digest) = escape_catalog
                        .get(clauses)
                        .expect("literal must be one of nine source-derived escape descriptors");
                    referenced_escape_digests.insert(digest.clone());
                    literal_reference
                        .entry(clauses.clone())
                        .or_insert_with(|| independent_bitset_counts_and_witnesses(clauses));
                }
            }
        }
        assert_eq!(literal_reference.len(), 9);
        assert_eq!(referenced_escape_digests.len(), 9);
        for (_, digest) in escape_catalog.values() {
            assert!(!known_descriptor_digests.contains(digest));
            assert!(known_descriptor_digests.insert(digest.clone()));
        }
        assert_eq!(known_descriptor_digests.len(), 36);

        let bank_clause_records: usize = (0_u8..27)
            .map(|address| resident.get(address).expect("resident bank body").clauses.len())
            .sum();
        let escape_clause_records: usize = (0_u8..9)
            .map(|source_slot| {
                escape_store.get(source_slot)
                    .expect("restored escape body").clauses.len()
            })
            .sum();
        assert_eq!(bank_clause_records, 618);
        assert_eq!(escape_clause_records, 206);
        assert_eq!(bank_clause_records + escape_clause_records, 824);
        let combined_store_bytes = resident_bytes.len() + escape_store_bytes.len();
        assert_eq!(resident_bytes.len(), 9_085);
        assert_eq!(escape_store_bytes.len(), 3_367);
        assert_eq!(combined_store_bytes, 12_452);
        assert_eq!(super::ORIGINAL_BANK_JSON.len(), 3_108);
        println!(
            "CIPC204C_SERIALIZED_INVENTORY|bank_descriptors=27|bank_clauses={bank_clause_records}|escape_descriptors=9|escape_clauses={escape_clause_records}|distinct_descriptors=36|stored_clause_records=824|resident_store_bytes={}|escape_store_bytes={}|combined_store_bytes={combined_store_bytes}|source_bank_bytes=3108|source_plus_stores_bytes={}",
            resident_bytes.len(),
            escape_store_bytes.len(),
            combined_store_bytes + super::ORIGINAL_BANK_JSON.len()
        );

        for (clauses, (counts, witnesses)) in &literal_reference {
            for (region, witness) in witnesses.iter().enumerate() {
                if let Some(assignment) = witness {
                    assert!(independent_witness_satisfies(clauses, *assignment));
                    assert_eq!(2 * usize::from(*assignment & 1) + usize::from((*assignment >> 1) & 1), region);
                } else {
                    assert_eq!(counts[region], 0);
                }
            }
        }

        for (name, sequence) in &streams {
            for &(anchor_name, mode, expected_len, expected_hash) in &PACKET_ANCHORS {
                if anchor_name != *name {
                    continue;
                }
                let (packet, stats) = encode_packet(sequence, mode);
                assert_eq!(packet.len(), expected_len, "{name} mode {mode} length");
                let digest = hash_bytes(&packet);
                assert_eq!(digest, expected_hash, "{name} mode {mode} SHA-256");

                if mode == 1 {
                    let decoded = decode_cipc59_mode1(&packet, expected_hash)
                        .expect("native mode-one decoder");
                    let expected: Vec<DecodedRecord> = sequence
                        .iter()
                        .map(|record| match record {
                            SourceRecord::Known(address) => {
                                DecodedRecord::BankAddress(*address)
                            }
                            SourceRecord::Literal(clauses) => {
                                let (counts, witnesses) = literal_reference
                                    .get(clauses)
                                    .expect("independent literal reference");
                                DecodedRecord::Literal {
                                    clauses: clauses.clone(),
                                    counts: *counts,
                                    witnesses: *witnesses,
                                }
                            }
                        })
                        .collect();
                    assert_eq!(decoded.len(), 4096);
                    assert_eq!(decoded, expected, "{name} record-by-record replay");

                    let payload_reads = decoded
                        .iter()
                        .filter(|record| matches!(record, DecodedRecord::BankAddress(_)))
                        .count();
                    for (source_record, decoded_record) in sequence.iter().zip(&decoded) {
                        match (source_record, decoded_record) {
                            (SourceRecord::Known(expected_address), DecodedRecord::BankAddress(address)) => {
                                assert_eq!(address, expected_address);
                                let row = &fixture_rows[usize::from(*address)];
                                assert_eq!(row.slot, *address / 3);
                                assert_eq!(row.orientation, *address % 3);
                                let payload = resident.get(*address).expect("resident payload read");
                                assert_eq!(payload.descriptor_sha256, row.descriptor_sha256);
                            }
                            (SourceRecord::Literal(expected_clauses), DecodedRecord::Literal { clauses, counts, witnesses }) => {
                                assert_eq!(clauses, expected_clauses);
                                let (source_slot, expected_digest) = escape_catalog
                                    .get(expected_clauses)
                                    .expect("source-derived escaped descriptor identity");
                                let stored_payload = escape_store
                                    .get(*source_slot)
                                    .expect("restored escape payload lookup");
                                assert_eq!(stored_payload.clauses, *expected_clauses);
                                assert_eq!(stored_payload.descriptor_sha256, *expected_digest);
                                assert_eq!(clauses, &stored_payload.clauses);
                                assert_eq!(
                                    hash_bytes(super::canonical_clauses_json(clauses).as_bytes()),
                                    *expected_digest
                                );
                                let (expected_counts, expected_witnesses) = literal_reference
                                    .get(expected_clauses)
                                    .expect("independent escape oracle");
                                assert_eq!(counts, expected_counts);
                                assert_eq!(witnesses, expected_witnesses);
                                assert_eq!(stored_payload.counts, *expected_counts);
                                assert_eq!(stored_payload.witnesses, *expected_witnesses);
                            }
                            _ => panic!("{name} decoded record kind changed"),
                        }
                    }
                    assert_eq!(payload_reads + stats.escapes, 4096);

                    let expected_stats = match *name {
                        "orbit" => (4088, 16, 8, 0),
                        "mixed" => (3134, 733, 962, 0),
                        "random" => (308, 281, 3788, 0),
                        "escape" => (2953, 593, 735, 408),
                        _ => unreachable!(),
                    };
                    assert_eq!(
                        (stats.moves, stats.runs, stats.resets, stats.escapes),
                        expected_stats,
                        "{name} stream totals"
                    );
                    if *name == "escape" {
                        assert_eq!(stats.escapes, 408);
                        assert_eq!(escape_catalog.len(), 9);
                        assert_eq!(known_descriptor_digests.len(), 36);
                        println!(
                            "CIPC204C_ESCAPE_PAYLOAD_BINDING|bank_descriptors=27|escape_descriptors=9|distinct_total=36|escaped_records={}|escape_store_bytes={}|PASS",
                            stats.escapes,
                            escape_store_bytes.len()
                        );
                    }
                }
            }
        }
    }


    fn write_unfiltered_ci_stderr(line: &str) {
        let mut output = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/stderr")
            .expect("open CI stderr");
        output.write_all(line.as_bytes()).expect("write CI stderr");
        output.write_all(b"\n").expect("terminate CI stderr line");
    }

    fn summarize_five_samples(samples: &mut [u128; 5]) -> (u128, u128, u128) {
        samples.sort_unstable();
        (samples[0], samples[2], samples[4])
    }

    fn process_rss_kib(field: &str) -> Option<u64> {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let prefix = format!("{field}:");
        status.lines().find_map(|line| {
            line.strip_prefix(&prefix)?
                .split_whitespace()
                .next()?
                .parse::<u64>()
                .ok()
        })
    }

    #[test]
    fn cipc204c_store_cost_ledger_in_isolated_subprocess() {
        const CHILD_ENV: &str = "CIPC204C_STORE_COST_LEDGER_CHILD";
        if std::env::var_os(CHILD_ENV).is_some() {
            let rss_before = process_rss_kib("VmRSS");
            let mut source_parse_samples = [0_u128; 5];
            let mut source_bank = None;
            for sample in &mut source_parse_samples {
                let started = Instant::now();
                source_bank = Some(
                    super::parse_original_cipc58_bank()
                        .expect("authenticate original CIPC58 bank"),
                );
                *sample = started.elapsed().as_nanos();
            }
            let source_bank = source_bank.expect("five source bank parses");
            let fixture_rows: Vec<super::Row> =
                super::FIXTURE.lines().skip(3).map(super::parse_row).collect();
            let mut address_generation_samples = [0_u128; 5];
            let mut address_payloads = Vec::with_capacity(27);
            for sample in &mut address_generation_samples {
                let started = Instant::now();
                let mut generated = Vec::with_capacity(27);
                for address in 0_u8..27 {
                    let row = fixture_rows.get(usize::from(address))
                        .expect("frozen address row");
                    generated.push(super::resolve_bank_address_from_source(
                        address, &source_bank, row,
                    ).expect("source-derived address payload"));
                }
                *sample = started.elapsed().as_nanos();
                address_payloads = generated;
            }

            let mut resident_insert_samples = [0_u128; 5];
            let mut resident = None;
            for sample in &mut resident_insert_samples {
                let started = Instant::now();
                let mut candidate = ResidentStore::new(27).expect("27-entry store");
                for (address, payload) in address_payloads.iter().enumerate() {
                    candidate.insert(address as u8, payload.clone())
                        .expect("resident payload insertion");
                }
                *sample = started.elapsed().as_nanos();
                resident = Some(candidate);
            }
            let resident = resident.expect("five resident-store insertions");

            let mut resident_export_samples = [0_u128; 5];
            let mut resident_bytes = Vec::new();
            for sample in &mut resident_export_samples {
                let started = Instant::now();
                resident_bytes = resident.export().expect("resident export");
                *sample = started.elapsed().as_nanos();
            }

            let mut resident_import_samples = [0_u128; 5];
            let mut restored_resident = None;
            for sample in &mut resident_import_samples {
                let started = Instant::now();
                restored_resident = Some(
                    ResidentStore::import(&resident_bytes).expect("resident restore"),
                );
                *sample = started.elapsed().as_nanos();
            }
            let resident = restored_resident.expect("five resident-store restorations");

            let mut escape_build_samples = [0_u128; 5];
            let mut escape_store = None;
            for sample in &mut escape_build_samples {
                let started = Instant::now();
                let mut candidate = EscapePayloadStore::new(9)
                    .expect("nine-entry escape store");
                for source_slot in 0_u8..9 {
                    let payload = derive_escape_payload(source_slot)
                        .expect("derive escape payload from source");
                    candidate.insert(source_slot, payload)
                        .expect("escape payload insertion");
                }
                *sample = started.elapsed().as_nanos();
                escape_store = Some(candidate);
            }
            let escape_store = escape_store.expect("five escape-store builds");

            let mut escape_export_samples = [0_u128; 5];
            let mut escape_bytes = Vec::new();
            for sample in &mut escape_export_samples {
                let started = Instant::now();
                escape_bytes = escape_store.export().expect("escape export");
                *sample = started.elapsed().as_nanos();
            }

            let mut escape_import_samples = [0_u128; 5];
            let mut restored_escape_store = None;
            for sample in &mut escape_import_samples {
                let started = Instant::now();
                restored_escape_store = Some(
                    EscapePayloadStore::import(&escape_bytes).expect("escape restore"),
                );
                *sample = started.elapsed().as_nanos();
            }
            let escape_store = restored_escape_store.expect("five escape-store restorations");
            let rss_after_stores = process_rss_kib("VmRSS");

            let mut stream_generation_samples = [0_u128; 5];
            let mut streams = Vec::new();
            for sample in &mut stream_generation_samples {
                let started = Instant::now();
                streams = generate_streams();
                *sample = started.elapsed().as_nanos();
            }

            let mut packet_replay_samples = [0_u128; 5];
            let mut decoded_records = 0_usize;
            for sample in &mut packet_replay_samples {
                let started = Instant::now();
                let mut decoded_count = 0_usize;
                for (_, sequence) in &streams {
                    let (packet, _) = encode_packet(sequence, 1);
                    let digest = hash_bytes(&packet);
                    let decoded = decode_cipc59_mode1(&packet, &digest)
                        .expect("native mode-one replay");
                    assert_eq!(decoded.len(), 4096);
                    decoded_count += decoded.len();
                }
                *sample = started.elapsed().as_nanos();
                decoded_records = decoded_count;
            }
            assert_eq!(decoded_records, 16_384);

            let mut witness_verify_samples = [0_u128; 5];
            for sample in &mut witness_verify_samples {
                let started = Instant::now();
                for (entry, source_slot) in source_bank.iter().zip(0_u8..9) {
                    let (counts, witnesses) =
                        super::recompute_counts_and_witnesses(&entry.clauses);
                    assert_eq!(counts, entry.counts);
                    assert_eq!(witnesses, entry.witnesses);
                    let escape = escape_store.get(source_slot).expect("escape witness payload");
                    let (bitset_counts, bitset_witnesses) =
                        independent_bitset_counts_and_witnesses(&escape.clauses);
                    assert_eq!(bitset_counts, escape.counts);
                    assert_eq!(bitset_witnesses, escape.witnesses);
                }
                *sample = started.elapsed().as_nanos();
            }

            let catalog = escape_descriptor_catalog();
            let mut lookup_clause_records = 0_usize;
            let mut restored_lookup_samples = [0_u128; 5];
            for sample in &mut restored_lookup_samples {
                let started = Instant::now();
                let mut clause_records = 0_usize;
                for (_, sequence) in &streams {
                    for record in sequence {
                        match record {
                            SourceRecord::Known(address) => {
                                let payload = resident.get(*address)
                                    .expect("resident address lookup");
                                clause_records += payload.clauses.len();
                            }
                            SourceRecord::Literal(clauses) => {
                                let (source_slot, digest) =
                                    catalog.get(clauses).expect("literal source binding");
                                let payload = escape_store.get(*source_slot)
                                    .expect("literal escape lookup");
                                assert_eq!(payload.descriptor_sha256, *digest);
                                clause_records += payload.clauses.len();
                            }
                        }
                    }
                }
                *sample = started.elapsed().as_nanos();
                lookup_clause_records = clause_records;
            }
            assert!(lookup_clause_records > 0);

            let rss_after_full = process_rss_kib("VmRSS");
            let rss_high_water = process_rss_kib("VmHWM");
            let rss_delta = |before: Option<u64>, after: Option<u64>| {
                match (before, after) {
                    (Some(before), Some(after)) => {
                        (i128::from(after) - i128::from(before)).to_string()
                    }
                    _ => "unavailable".to_owned(),
                }
            };
            let rss_text = |value: Option<u64>| {
                value.map_or_else(|| "unavailable".to_owned(), |number| number.to_string())
            };
            let (source_parse_min, source_parse_median, source_parse_max) =
                summarize_five_samples(&mut source_parse_samples);
            let (address_generation_min, address_generation_median, address_generation_max) =
                summarize_five_samples(&mut address_generation_samples);
            let (resident_insert_min, resident_insert_median, resident_insert_max) =
                summarize_five_samples(&mut resident_insert_samples);
            let (resident_export_min, resident_export_median, resident_export_max) =
                summarize_five_samples(&mut resident_export_samples);
            let (resident_import_min, resident_import_median, resident_import_max) =
                summarize_five_samples(&mut resident_import_samples);
            let (escape_build_min, escape_build_median, escape_build_max) =
                summarize_five_samples(&mut escape_build_samples);
            let (escape_export_min, escape_export_median, escape_export_max) =
                summarize_five_samples(&mut escape_export_samples);
            let (escape_import_min, escape_import_median, escape_import_max) =
                summarize_five_samples(&mut escape_import_samples);
            let (stream_generation_min, stream_generation_median, stream_generation_max) =
                summarize_five_samples(&mut stream_generation_samples);
            let (packet_replay_min, packet_replay_median, packet_replay_max) =
                summarize_five_samples(&mut packet_replay_samples);
            let (witness_verify_min, witness_verify_median, witness_verify_max) =
                summarize_five_samples(&mut witness_verify_samples);
            let (restored_lookup_min, restored_lookup_median, restored_lookup_max) =
                summarize_five_samples(&mut restored_lookup_samples);
            let ledger = format!(
                "CIPC204C_COST_LEDGER|samples=5|source_parse_ns_min={source_parse_min}|source_parse_ns_median={source_parse_median}|source_parse_ns_max={source_parse_max}|address_generation_ns_min={address_generation_min}|address_generation_ns_median={address_generation_median}|address_generation_ns_max={address_generation_max}|resident_insert_ns_min={resident_insert_min}|resident_insert_ns_median={resident_insert_median}|resident_insert_ns_max={resident_insert_max}|resident_export_ns_min={resident_export_min}|resident_export_ns_median={resident_export_median}|resident_export_ns_max={resident_export_max}|resident_import_ns_min={resident_import_min}|resident_import_ns_median={resident_import_median}|resident_import_ns_max={resident_import_max}|escape_build_ns_min={escape_build_min}|escape_build_ns_median={escape_build_median}|escape_build_ns_max={escape_build_max}|escape_export_ns_min={escape_export_min}|escape_export_ns_median={escape_export_median}|escape_export_ns_max={escape_export_max}|escape_import_ns_min={escape_import_min}|escape_import_ns_median={escape_import_median}|escape_import_ns_max={escape_import_max}|stream_generation_ns_min={stream_generation_min}|stream_generation_ns_median={stream_generation_median}|stream_generation_ns_max={stream_generation_max}|four_stream_encode_decode_ns_min={packet_replay_min}|four_stream_encode_decode_ns_median={packet_replay_median}|four_stream_encode_decode_ns_max={packet_replay_max}|independent_witness_verify_ns_min={witness_verify_min}|independent_witness_verify_ns_median={witness_verify_median}|independent_witness_verify_ns_max={witness_verify_max}|restored_lookup_ns_min={restored_lookup_min}|restored_lookup_ns_median={restored_lookup_median}|restored_lookup_ns_max={restored_lookup_max}|resident_serialized_bytes={}|escape_serialized_bytes={}|source_bank_bytes=3108|decoded_records={decoded_records}|lookup_clause_records={lookup_clause_records}|rss_before_kib={}|rss_after_stores_kib={}|rss_store_delta_kib={}|rss_after_full_kib={}|rss_full_delta_kib={}|rss_high_water_kib={}",
                resident_bytes.len(),
                escape_bytes.len(),
                rss_text(rss_before),
                rss_text(rss_after_stores),
                rss_delta(rss_before, rss_after_stores),
                rss_text(rss_after_full),
                rss_delta(rss_before, rss_after_full),
                rss_text(rss_high_water)
            );
            write_unfiltered_ci_stderr(&ledger);
            return;
        }

        let executable = std::env::current_exe().expect("current Rust test executable");
        let output = Command::new(executable)
            .arg("--exact")
            .arg("cipc204_brown_triple::cipc204c_native_four_stream_generator::cipc204c_store_cost_ledger_in_isolated_subprocess")
            .arg("--nocapture")
            .env(CHILD_ENV, "1")
            .output()
            .expect("run isolated Rust cost-ledger subprocess");
        assert!(
            output.status.success(),
            "cost-ledger subprocess failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let child_stderr = String::from_utf8_lossy(&output.stderr);
        let ledger = child_stderr.lines()
            .find(|line| line.starts_with("CIPC204C_COST_LEDGER|"))
            .expect("isolated cost-ledger result");
        write_unfiltered_ci_stderr(ledger);
    }

    fn framed_packet(bank_digest: [u8; 32], count: u32, writer: &BitWriter) -> Vec<u8> {
        let mut packet = b"C359".to_vec();
        packet.push(1);
        packet.extend_from_slice(&bank_digest);
        packet.extend_from_slice(&count.to_be_bytes());
        packet.extend_from_slice(&(writer.bit_len as u32).to_be_bytes());
        packet.extend_from_slice(&writer.bytes);
        packet
    }

    #[test]
    fn cipc204c_empty_resident_store_rejects_missing_payload_lookups() {
        let store = ResidentStore::new(27).expect("valid empty resident store");
        assert_eq!(store.len(), 0);
        for address in 0_u8..27 {
            assert_eq!(store.get(address), None);
        }
    }

    #[test]
    fn cipc204c_mode_one_decoder_rejects_structural_negative_controls() {
        let bank = hex_digest_bytes(BANK_SHA256).expect("bank digest");

        let mut move_without_state = BitWriter::default();
        move_without_state.put(0, 2);
        move_without_state.put(0, 8);
        move_without_state.put(1, 1);
        let packet = framed_packet(bank, 1, &move_without_state);
        assert_eq!(
            decode_cipc59_mode1(&packet, &hash_bytes(&packet)),
            Err("move without previous address")
        );

        let mut reserved_tag = BitWriter::default();
        reserved_tag.put(3, 2);
        let packet = framed_packet(bank, 1, &reserved_tag);
        assert_eq!(
            decode_cipc59_mode1(&packet, &hash_bytes(&packet)),
            Err("reserved packet tag")
        );

        let mut invalid_address = BitWriter::default();
        invalid_address.put(1, 2);
        invalid_address.put(31, 5);
        let packet = framed_packet(bank, 1, &invalid_address);
        assert_eq!(
            decode_cipc59_mode1(&packet, &hash_bytes(&packet)),
            Err("address out of range")
        );

        let mut valid_address = BitWriter::default();
        valid_address.put(1, 2);
        valid_address.put(0, 5);

        let mut unknown_decoder = framed_packet(bank, 1, &valid_address);
        unknown_decoder[4] = 2;
        assert_eq!(
            decode_cipc59_mode1(&unknown_decoder, &hash_bytes(&unknown_decoder)),
            Err("invalid packet header")
        );

        let packet = framed_packet([0; 32], 1, &valid_address);
        assert_eq!(
            decode_cipc59_mode1(&packet, &hash_bytes(&packet)),
            Err("bank anchor mismatch")
        );

        let packet = framed_packet(bank, 2, &valid_address);
        assert_eq!(
            decode_cipc59_mode1(&packet, &hash_bytes(&packet)),
            Err("truncated tag")
        );

        let mut short_framing = framed_packet(bank, 1, &valid_address);
        short_framing[41..45].copy_from_slice(&16_u32.to_be_bytes());
        assert_eq!(
            decode_cipc59_mode1(&short_framing, &hash_bytes(&short_framing)),
            Err("invalid packet length")
        );

        let mut bad_padding = valid_address;
        *bad_padding.bytes.last_mut().expect("payload byte") |= 1;
        let packet = framed_packet(bank, 1, &bad_padding);
        assert_eq!(
            decode_cipc59_mode1(&packet, &hash_bytes(&packet)),
            Err("nonzero padding")
        );

        let mut trailing_bits = BitWriter::default();
        trailing_bits.put(1, 2);
        trailing_bits.put(0, 5);
        trailing_bits.put(1, 1);
        let packet = framed_packet(bank, 1, &trailing_bits);
        assert_eq!(
            decode_cipc59_mode1(&packet, &hash_bytes(&packet)),
            Err("trailing packet bits")
        );

        let mut truncated_literal = BitWriter::default();
        truncated_literal.put(2, 2);
        let packet = framed_packet(bank, 1, &truncated_literal);
        assert_eq!(
            decode_cipc59_mode1(&packet, &hash_bytes(&packet)),
            Err("truncated literal clause count")
        );
    }
}
