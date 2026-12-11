//! CIPC-ABC-01: exact prime-power surplus identity for primitive a+b=c.
//! This module certifies finite u64 instances only; it does not prove a
//! uniform ABC bound. Integer-only, dependency-free, and unsafe-free.

/// Exact unsigned 192-bit integer stored as three little-endian u64 limbs.
/// This is sufficient for rad(abc) and both sides of the identity when
/// a,b,c are u64 and a+b=c.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct U192 {
    pub limbs: [u64; 3],
}

impl U192 {
    pub const fn from_u128(value: u128) -> Self {
        Self { limbs: [value as u64, (value >> 64) as u64, 0] }
    }

    pub fn checked_mul_u64(self, rhs: u64) -> Option<Self> {
        let mut out = [0_u64; 3];
        let mut carry = 0_u128;
        for (i, limb) in self.limbs.iter().enumerate() {
            let product = u128::from(*limb) * u128::from(rhs) + carry;
            out[i] = product as u64;
            carry = product >> 64;
        }
        if carry != 0 { return None; }
        Some(Self { limbs: out })
    }

    pub const fn to_u128(self) -> Option<u128> {
        if self.limbs[2] != 0 { return None; }
        Some((self.limbs[1] as u128) << 64 | self.limbs[0] as u128)
    }
}

/// Minimal unsigned arbitrary-precision integer for exact exponent comparisons.
/// Limbs are little-endian base 2^64. A fixed resource ceiling makes hostile
/// exponents fail closed instead of requesting unbounded memory.
#[derive(Clone, Debug, Eq, PartialEq)]
struct BigNat {
    limbs: Vec<u64>,
}

impl BigNat {
    const MAX_LIMBS: usize = 1024;

    fn from_u128(value: u128) -> Self {
        let mut limbs = vec![value as u64, (value >> 64) as u64];
        while limbs.len() > 1 && limbs.last() == Some(&0) { limbs.pop(); }
        Self { limbs }
    }

    fn from_u192(value: U192) -> Self {
        let mut limbs = value.limbs.to_vec();
        while limbs.len() > 1 && limbs.last() == Some(&0) { limbs.pop(); }
        Self { limbs }
    }

    fn one() -> Self { Self { limbs: vec![1] } }

    fn checked_mul(&self, rhs: &Self) -> Option<Self> {
        if (self.limbs.len() == 1 && self.limbs[0] == 0)
            || (rhs.limbs.len() == 1 && rhs.limbs[0] == 0) {
            return Some(Self { limbs: vec![0] });
        }
        let length = self.limbs.len().checked_add(rhs.limbs.len())?;
        if length > Self::MAX_LIMBS { return None; }
        let mut out = vec![0_u64; length];
        for (i, &left) in self.limbs.iter().enumerate() {
            let mut carry = 0_u128;
            for (j, &right) in rhs.limbs.iter().enumerate() {
                let index = i + j;
                let product = u128::from(left) * u128::from(right)
                    + u128::from(out[index]) + carry;
                out[index] = product as u64;
                carry = product >> 64;
            }
            let mut index = i + rhs.limbs.len();
            while carry != 0 {
                if index >= out.len() { return None; }
                let sum = u128::from(out[index]) + carry;
                out[index] = sum as u64;
                carry = sum >> 64;
                index += 1;
            }
        }
        while out.len() > 1 && out.last() == Some(&0) { out.pop(); }
        Some(Self { limbs: out })
    }

    fn checked_pow(&self, mut exponent: u32) -> Option<Self> {
        let mut base = self.clone();
        let mut result = Self::one();
        while exponent != 0 {
            if exponent & 1 == 1 { result = result.checked_mul(&base)?; }
            exponent >>= 1;
            if exponent != 0 { base = base.checked_mul(&base)?; }
        }
        Some(result)
    }

    fn cmp_value(&self, rhs: &Self) -> core::cmp::Ordering {
        match self.limbs.len().cmp(&rhs.limbs.len()) {
            core::cmp::Ordering::Equal => {
                for (left, right) in self.limbs.iter().rev().zip(rhs.limbs.iter().rev()) {
                    match left.cmp(right) {
                        core::cmp::Ordering::Equal => {}
                        order => return order,
                    }
                }
                core::cmp::Ordering::Equal
            }
            order => order,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SurplusCertificate {
    pub a: u64,
    pub b: u64,
    pub c: u64,
    /// Verified prime-power factorizations of a, b and c.
    pub a_valuations: Vec<(u64, u32)>,
    pub b_valuations: Vec<(u64, u32)>,
    pub c_valuations: Vec<(u64, u32)>,
    pub radical_ab: u128,
    pub radical_abc: U192,
    pub surplus_c: u128,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerifyError {
    ZeroInput,
    SumOverflow,
    SumMismatch,
    NotCoprime,
    ArithmeticOverflow,
    InvalidPrimeSupport,
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn mul_mod(a: u64, b: u64, modulus: u64) -> u64 {
    ((u128::from(a) * u128::from(b)) % u128::from(modulus)) as u64
}

fn pow_mod(mut base: u64, mut exponent: u64, modulus: u64) -> u64 {
    let mut result = 1_u64;
    while exponent != 0 {
        if exponent & 1 == 1 { result = mul_mod(result, base, modulus); }
        exponent >>= 1;
        if exponent != 0 { base = mul_mod(base, base, modulus); }
    }
    result
}

/// Deterministic Miller-Rabin for the complete u64 range, using the proven
/// seven-base set {2,325,9375,28178,450775,9780504,1795265022}.
fn is_prime(n: u64) -> bool {
    if n < 2 { return false; }
    for p in [2_u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n % p == 0 { return n == p; }
    }
    let mut d = n - 1;
    let shifts = d.trailing_zeros();
    d >>= shifts;
    for base in [2_u64, 325, 9_375, 28_178, 450_775, 9_780_504, 1_795_265_022] {
        let a = base % n;
        if a == 0 { continue; }
        let mut x = pow_mod(a, d, n);
        if x == 1 || x == n - 1 { continue; }
        let mut passed = false;
        for _ in 1..shifts {
            x = mul_mod(x, x, n);
            if x == n - 1 { passed = true; break; }
        }
        if !passed { return false; }
    }
    true
}

/// Trial-factor a u64 exactly. This is a transparent reference verifier,
/// not a fast general-purpose factorization algorithm.
pub fn factor_u64(mut n: u64) -> Option<Vec<(u64, u32)>> {
    if n == 0 { return None; }
    let mut out = Vec::new();
    let mut p = 2_u64;
    while p <= n / p {
        if n % p == 0 {
            let mut e = 0_u32;
            while n % p == 0 {
                n /= p;
                e = e.checked_add(1)?;
            }
            out.push((p, e));
        }
        p = if p == 2 { 3 } else { p.checked_add(2)? };
    }
    if n > 1 { out.push((n, 1)); }
    Some(out)
}

/// Check a supplied prime-power factorization certificate for a u64 value.
/// Factors must be strictly increasing primes with positive exponents, and
/// their exact product must equal n. This avoids trial-factorizing n when a
/// producer can supply a factorization witness.
pub fn verify_factorization(n: u64, factors: &[(u64, u32)]) -> bool {
    if n == 0 { return false; }
    let mut product = 1_u128;
    let mut previous = 0_u64;
    for &(p, exponent) in factors {
        if exponent == 0 || p <= previous || !is_prime(p) { return false; }
        let mut power = 1_u128;
        for _ in 0..exponent {
            let Some(next) = power.checked_mul(u128::from(p)) else { return false; };
            power = next;
            if power > u128::from(n) { return false; }
        }
        let Some(next) = product.checked_mul(power) else { return false; };
        product = next;
        if product > u128::from(n) { return false; }
        previous = p;
    }
    product == u128::from(n)
}

fn radical_from_factors(factors: &[(u64, u32)]) -> Option<u128> {
    let mut out = 1_u128;
    let mut previous = 0_u64;
    for &(p, e) in factors {
        if e == 0 || p <= previous || !is_prime(p) { return None; }
        out = out.checked_mul(u128::from(p))?;
        previous = p;
    }
    Some(out)
}

fn surplus_from_factors(factors: &[(u64, u32)]) -> Option<u128> {
    let mut out = 1_u128;
    for &(p, e) in factors {
        if e == 0 { return None; }
        let mut power = 1_u128;
        for _ in 1..e {
            power = power.checked_mul(u128::from(p))?;
        }
        out = out.checked_mul(power)?;
    }
    Some(out)
}

/// Verify one exact all-prime p-adic cancellation witness for a+b=c.
/// The prime-power divisibility checks are performed with checked u64 products;
/// overflow of p^(e+1) proves that this larger power cannot divide a u64 sum.
pub fn verify_p_adic_witness(a: u64, b: u64, p: u64, e: u32) -> bool {
    if a == 0 || b == 0 || e == 0 || !is_prime(p) || gcd(a, b) != 1 {
        return false;
    }
    let Some(c) = a.checked_add(b) else { return false; };
    let mut p_to_e = 1_u64;
    for _ in 0..e {
        let Some(next) = p_to_e.checked_mul(p) else { return false; };
        p_to_e = next;
    }
    if c % p_to_e != 0 { return false; }
    match p_to_e.checked_mul(p) {
        Some(p_to_e_plus_one) => c % p_to_e_plus_one != 0,
        None => true,
    }
}

/// Verify a primitive positive triple from independently supplied
/// factorization witnesses for a, b and c.
pub fn certify_from_factorizations(
    a: u64,
    b: u64,
    c: u64,
    fa: &[(u64, u32)],
    fb: &[(u64, u32)],
    fc: &[(u64, u32)],
) -> Result<SurplusCertificate, VerifyError> {
    if a == 0 || b == 0 || c == 0 { return Err(VerifyError::ZeroInput); }
    let sum = a.checked_add(b).ok_or(VerifyError::SumOverflow)?;
    if sum != c { return Err(VerifyError::SumMismatch); }
    if gcd(a, b) != 1 { return Err(VerifyError::NotCoprime); }
    if !verify_factorization(a, fa) || !verify_factorization(b, fb)
        || !verify_factorization(c, fc)
    {
        return Err(VerifyError::InvalidPrimeSupport);
    }
    let ra = radical_from_factors(fa).ok_or(VerifyError::InvalidPrimeSupport)?;
    let rb = radical_from_factors(fb).ok_or(VerifyError::InvalidPrimeSupport)?;
    let rc = radical_from_factors(fc).ok_or(VerifyError::InvalidPrimeSupport)?;
    let radical_ab = ra.checked_mul(rb).ok_or(VerifyError::ArithmeticOverflow)?;
    let radical_abc = U192::from_u128(radical_ab)
        .checked_mul_u64(u64::try_from(rc).map_err(|_| VerifyError::ArithmeticOverflow)?)
        .ok_or(VerifyError::ArithmeticOverflow)?;
    let surplus_c = surplus_from_factors(fc).ok_or(VerifyError::ArithmeticOverflow)?;

    // Compare both sides in 192 bits: rad(abc) can exceed u128 even when
    // each of a, b and c is a valid u64 and their sum is exact.
    let lhs = U192::from_u128(radical_ab).checked_mul_u64(c)
        .ok_or(VerifyError::ArithmeticOverflow)?;
    let rhs = radical_abc.checked_mul_u64(
        u64::try_from(surplus_c).map_err(|_| VerifyError::ArithmeticOverflow)?
    ).ok_or(VerifyError::ArithmeticOverflow)?;
    if lhs != rhs { return Err(VerifyError::InvalidPrimeSupport); }

    Ok(SurplusCertificate {
        a, b, c,
        a_valuations: fa.to_vec(),
        b_valuations: fb.to_vec(),
        c_valuations: fc.to_vec(),
        radical_ab, radical_abc, surplus_c,
    })
}

/// Reference path: trial-factor each input, then replay the same independent
/// factorization-certificate verifier used by external witness producers.
pub fn certify(a: u64, b: u64, c: u64) -> Result<SurplusCertificate, VerifyError> {
    if a == 0 || b == 0 || c == 0 { return Err(VerifyError::ZeroInput); }
    let sum = a.checked_add(b).ok_or(VerifyError::SumOverflow)?;
    if sum != c { return Err(VerifyError::SumMismatch); }
    if gcd(a, b) != 1 { return Err(VerifyError::NotCoprime); }
    let fa = factor_u64(a).ok_or(VerifyError::InvalidPrimeSupport)?;
    let fb = factor_u64(b).ok_or(VerifyError::InvalidPrimeSupport)?;
    let fc = factor_u64(c).ok_or(VerifyError::InvalidPrimeSupport)?;
    certify_from_factorizations(a, b, c, &fa, &fb, &fc)
}

/// Verify the rational-epsilon instance inequality using integer arithmetic:
/// S_c^s < M * rad(ab)^s * rad(abc)^r.
/// A successful call checks this one triple and does not establish uniformity.
pub fn check_rational_bound(
    cert: &SurplusCertificate,
    r: u32,
    s: u32,
    multiplier: u128,
) -> Option<bool> {
    if r == 0 || s == 0 || multiplier == 0 { return None; }
    // Public certificate fields are untrusted input: verify the supplied
    // factorization witnesses and reconstruct every derived field without
    // trial-factorizing the source integers again.
    let replay = certify_from_factorizations(
        cert.a, cert.b, cert.c,
        &cert.a_valuations, &cert.b_valuations, &cert.c_valuations,
    ).ok()?;
    if replay != *cert { return None; }
    let left = BigNat::from_u128(cert.surplus_c).checked_pow(s)?;
    let right = BigNat::from_u128(multiplier)
        .checked_mul(&BigNat::from_u128(cert.radical_ab).checked_pow(s)?)?
        .checked_mul(&BigNat::from_u192(cert.radical_abc).checked_pow(r)?)?;
    Some(left.cmp_value(&right) == core::cmp::Ordering::Less)
}

/// Exact integer-only test for quality q=log(c)/log(rad(abc)) > 1+r/s.
/// This is a finite-instance diagnostic, not a statement about infinitely many triples.
pub fn check_quality_exceeds(
    cert: &SurplusCertificate,
    r: u32,
    s: u32,
) -> Option<bool> {
    if r == 0 || s == 0 { return None; }
    let replay = certify_from_factorizations(
        cert.a, cert.b, cert.c,
        &cert.a_valuations, &cert.b_valuations, &cert.c_valuations,
    ).ok()?;
    if replay != *cert { return None; }
    let exponent = s.checked_add(r)?;
    let left = BigNat::from_u128(u128::from(cert.c)).checked_pow(s)?;
    let right = BigNat::from_u192(cert.radical_abc).checked_pow(exponent)?;
    Some(left.cmp_value(&right) == core::cmp::Ordering::Greater)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abc_01_high_quality_example_exact_identity() {
        // 3 + 5^3 = 2^7; rad(ab)=15, rad(abc)=30, S_c=2^6.
        let cert = certify(3, 125, 128).unwrap();
        assert_eq!(cert.c_valuations, vec![(2, 7)]);
        assert_eq!(cert.radical_ab, 15);
        assert_eq!(cert.radical_abc.to_u128(), Some(30));
        assert_eq!(cert.surplus_c, 64);
        assert_eq!(
            U192::from_u128(128_u128 * cert.radical_ab),
            cert.radical_abc.checked_mul_u64(64).unwrap()
        );
        assert_eq!(check_rational_bound(&cert, 1, 1, 100), Some(true));
        let mut tampered = cert.clone();
        tampered.surplus_c += 1;
        assert_eq!(check_rational_bound(&tampered, 1, 1, 100), None);
    }

    #[test]
    fn exhaustive_small_primitive_triples_replay_identity() {
        let mut accepted = 0_u64;
        for a in 1_u64..=80 {
            for b in 1_u64..=80 {
                if gcd(a, b) != 1 { continue; }
                let c = a + b;
                let cert = certify(a, b, c).unwrap();
                assert_eq!(cert.c_valuations, factor_u64(c).unwrap());
                assert_eq!(
                    u128::from(c) * cert.radical_ab,
                    cert.radical_abc.to_u128().unwrap() * cert.surplus_c
                );
                // Every prime-power contribution in c is an exact
                // cancellation witness: p divides neither input, and
                // p^(e+1) does not divide the sum.
                for &(p, exponent) in &cert.c_valuations {
                    assert_ne!(a % p, 0);
                    assert_ne!(b % p, 0);
                    assert!(verify_p_adic_witness(a, b, p, exponent));
                    if exponent > 1 {
                        assert!(!verify_p_adic_witness(a, b, p, exponent - 1));
                    }
                }
                accepted += 1;
            }
        }
        assert_eq!(accepted, 3931);
    }

    #[test]
    fn supplied_factorizations_are_independently_verified() {
        let fa = [(3, 1)];
        let fb = [(5, 3)];
        let fc = [(2, 7)];
        assert!(verify_factorization(3, &fa));
        assert!(verify_factorization(125, &fb));
        assert!(verify_factorization(128, &fc));
        let cert = certify_from_factorizations(3, 125, 128, &fa, &fb, &fc).unwrap();
        assert_eq!(cert.surplus_c, 64);
        assert!(!verify_factorization(3, &[(3, 2)]));
        assert!(!verify_factorization(3, &[(4, 1)]));
        assert!(!verify_factorization(3, &[(3, 1), (2, 1)]));
        assert!(!verify_factorization(1, &[(2, 1)]));
    }

    #[test]
    fn published_high_quality_abc_examples_have_exact_surplus_certificates() {
        // Reyssat record: 2 + 3^10*109 = 23^5; rad(abc)=15,042.
        let record = certify_from_factorizations(
            2, 6_436_341, 6_436_343,
            &[(2, 1)], &[(3, 10), (109, 1)], &[(23, 5)],
        ).unwrap();
        assert_eq!(record.radical_ab, 654);
        assert_eq!(record.radical_abc.to_u128(), Some(15_042));
        assert_eq!(record.surplus_c, 23_u128.pow(4));
        assert_eq!(check_rational_bound(&record, 1, 1, 1), Some(true));
        assert_eq!(check_quality_exceeds(&record, 1, 2), Some(true));

        // Another established high-quality example: 1 + 2*3^7 = 5^4*7.
        let second = certify_from_factorizations(
            1, 4_374, 4_375,
            &[], &[(2, 1), (3, 7)], &[(5, 4), (7, 1)],
        ).unwrap();
        assert_eq!(second.radical_ab, 6);
        assert_eq!(second.radical_abc.to_u128(), Some(210));
        assert_eq!(second.surplus_c, 125);
        assert_eq!(check_rational_bound(&second, 1, 1, 1), Some(true));
        assert_eq!(check_quality_exceeds(&second, 1, 2), Some(true));
    }

    #[test]
    fn leiden_published_high_quality_regression_batch_exactly_replays() {
        // Eight additional rows from Bart de Smit's published q>1.4 list.
        // All inputs fit the verifier's u64 domain; factorization witnesses
        // are copied from the published prime-power forms, not rediscovered.
        let cases = [
            (
                121_u64, 48_234_375_u64, 48_234_496_u64,
                &[(11, 2)][..],
                &[(3, 2), (5, 6), (7, 3)][..],
                &[(2, 21), (23, 1)][..],
                53_130_u128, 1_048_576_u128,
            ),
            (
                24_833_u64, 5_020_969_537_415_167_u64, 5_020_969_537_440_000_u64,
                &[(19, 1), (1307, 1)][..],
                &[(7, 1), (29, 2), (31, 8)][..],
                &[(2, 8), (3, 22), (5, 4)][..],
                4_688_222_070_u128, 167_365_651_248_000_u128,
            ),
            (
                283_u64, 8_251_953_125_u64, 8_251_953_408_u64,
                &[(283, 1)][..],
                &[(5, 11), (13, 2)][..],
                &[(2, 8), (3, 8), (17, 3)][..],
                1_876_290_u128, 80_901_504_u128,
            ),
            (
                343_u64, 59_049_u64, 59_392_u64,
                &[(7, 3)][..],
                &[(3, 10)][..],
                &[(2, 11), (29, 1)][..],
                1_218_u128, 1_024_u128,
            ),
            (
                125_u64, 11_174_240_024_064_u64, 11_174_240_024_189_u64,
                &[(5, 3)][..],
                &[(2, 9), (3, 17), (13, 2)][..],
                &[(11, 5), (17, 1), (31, 3), (137, 1)][..],
                309_733_710_u128, 14_070_001_u128,
            ),
            (
                611_596_453_u64, 5_368_709_120_u64, 5_980_305_573_u64,
                &[(13, 1), (19, 6)][..],
                &[(2, 30), (5, 1)][..],
                &[(3, 13), (11, 2), (31, 1)][..],
                2_526_810_u128, 5_845_851_u128,
            ),
            (
                20_218_313_059_443_u64, 121_517_356_341_481_357_u64,
                121_537_574_654_540_800_u64,
                &[(3, 18), (23, 1), (2269, 1)][..],
                &[(17, 3), (29, 1), (31, 8)][..],
                &[(2, 10), (5, 2), (7, 15)][..],
                167_490_523_410_u128, 1_736_251_066_493_440_u128,
            ),
            (
                10_023_806_115_968_u64, 236_997_656_946_088_771_u64,
                237_007_680_752_204_739_u64,
                &[(2, 7), (23, 8)][..],
                &[(19, 9), (857, 2)][..],
                &[(3, 22), (13, 1), (47, 2), (263, 1)][..],
                361_085_848_422_u128, 491_636_600_541_u128,
            ),
        ];

        for (a, b, c, fa, fb, fc, expected_radical, expected_surplus) in cases {
            let cert = certify_from_factorizations(a, b, c, fa, fb, fc).unwrap();
            assert_eq!(cert.radical_abc.to_u128(), Some(expected_radical));
            assert_eq!(cert.surplus_c, expected_surplus);
            assert_eq!(check_quality_exceeds(&cert, 1, 2), Some(true));
            for &(p, exponent) in fc {
                assert!(verify_p_adic_witness(a, b, p, exponent));
            }
        }
    }

    #[test]
    fn bignat_cross_limb_multiplication_and_order_are_exact() {
        let maximum = BigNat::from_u128(u128::MAX);
        let square = maximum.checked_mul(&maximum).unwrap();
        assert_eq!(
            square.limbs,
            vec![1, 0, u64::MAX - 1, u64::MAX]
        );
        assert_eq!(square.cmp_value(&maximum), core::cmp::Ordering::Greater);
        assert_eq!(maximum.cmp_value(&maximum), core::cmp::Ordering::Equal);
        assert_eq!(
            BigNat::from_u128(0).checked_mul(&square),
            Some(BigNat::from_u128(0))
        );
    }

    #[test]
    fn arbitrary_precision_exponent_checks_exceed_u128_exactly() {
        let cert = certify(3, 125, 128).unwrap();
        assert_eq!(check_rational_bound(&cert, 100, 100, 1), Some(true));
        assert_eq!(check_quality_exceeds(&cert, 100, 100), Some(false));

        // A resource cap must fail closed, never return a guessed comparison.
        assert_eq!(check_quality_exceeds(&cert, 1_000_000, 1_000_000), None);
    }

    #[test]
    fn rational_bound_replays_supplied_large_factorizations() {
        let a = 4_294_967_279_u64;
        let b = 125_u64;
        let c = a + b;
        let fa = [(a, 1)];
        let fb = [(5, 3)];
        let fc = factor_u64(c).unwrap();
        let cert = certify_from_factorizations(a, b, c, &fa, &fb, &fc).unwrap();
        assert_eq!(check_rational_bound(&cert, 1, 1, 1), Some(true));
        let mut altered = cert.clone();
        altered.a_valuations[0].1 += 1;
        assert_eq!(check_rational_bound(&altered, 1, 1, u128::MAX), None);
    }

    #[test]
    fn adversarial_factorization_and_cancellation_witnesses_are_rejected() {
        let fa = [(3, 1)];
        let fb = [(5, 3)];
        let fc = [(2, 7)];
        assert_eq!(
            certify_from_factorizations(3, 125, 128, &fa, &fb, &[(2, 6)]),
            Err(VerifyError::InvalidPrimeSupport)
        );
        assert_eq!(
            certify_from_factorizations(3, 125, 128, &fa, &[(5, 2)], &fc),
            Err(VerifyError::InvalidPrimeSupport)
        );
        assert_eq!(
            certify_from_factorizations(3, 125, 128, &fa, &fb, &[(2, 7), (3, 0)]),
            Err(VerifyError::InvalidPrimeSupport)
        );
        // Exact valuation 7 is accepted; both under- and overclaims fail.
        assert!(verify_p_adic_witness(3, 125, 2, 7));
        assert!(!verify_p_adic_witness(3, 125, 2, 6));
        assert!(!verify_p_adic_witness(3, 125, 2, 8));
        assert!(!verify_p_adic_witness(3, 125, 3, 1));
    }

    #[test]
    fn deterministic_u64_primality_rejects_pseudoprimes() {
        assert!(is_prime(18_446_744_073_709_551_557));
        assert!(verify_factorization(
            18_446_743_979_220_271_189,
            &[(4_294_967_279, 1), (4_294_967_291, 1)]
        ));
        assert!(!is_prime(341_550_071_728_321));
        assert!(!is_prime(3_825_123_056_546_413_051));
    }

    #[test]
    fn exact_p_adic_witnesses_cover_binary_and_odd_primes() {
        assert!(verify_p_adic_witness(3, 125, 2, 7));
        assert!(verify_p_adic_witness(1, 8, 3, 2));
        assert!(verify_p_adic_witness(2, 3, 5, 1));
        assert!(verify_p_adic_witness(3, 5, 2, 3));
        assert!(!verify_p_adic_witness(3, 125, 2, 6));
        assert!(!verify_p_adic_witness(3, 125, 4, 1));
        assert!(!verify_p_adic_witness(2, 4, 3, 1));
    }

    #[test]
    fn u192_products_preserve_full_u64_identity_width() {
        // (2^126) * (2^64-1) is 190 bits and cannot fit in u128.
        let value = U192::from_u128(1_u128 << 126)
            .checked_mul_u64(u64::MAX).unwrap();
        assert_eq!(value.limbs, [0, 13_835_058_055_282_163_712, 4_611_686_018_427_387_903]);
        assert_eq!(value.to_u128(), None);
        assert_eq!(U192::from_u128(30).to_u128(), Some(30));
    }

    #[test]
    fn reject_nonprimitive_wrong_and_zero_inputs() {
        assert_eq!(certify(2, 4, 6), Err(VerifyError::NotCoprime));
        assert_eq!(certify(3, 5, 9), Err(VerifyError::SumMismatch));
        assert_eq!(certify(0, 1, 1), Err(VerifyError::ZeroInput));
        assert_eq!(factor_u64(0), None);
        assert_eq!(check_rational_bound(
            &certify(3, 125, 128).unwrap(), 0, 1, 2
        ), None);
    }

    #[test]
    fn factorization_and_valuation_controls() {
        assert_eq!(factor_u64(1), Some(vec![]));
        assert_eq!(factor_u64(72), Some(vec![(2, 3), (3, 2)]));
        assert_eq!(factor_u64(9973), Some(vec![(9973, 1)]));
        assert_eq!(radical_from_factors(&[(4, 1)]), None);
        assert_eq!(radical_from_factors(&[(3, 1), (2, 1)]), None);
    }
}
