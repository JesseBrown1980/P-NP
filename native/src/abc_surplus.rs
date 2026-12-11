//! CIPC-ABC-01: exact prime-power surplus identity for primitive a+b=c.
//! This module certifies finite u64 instances only; it does not prove a
//! uniform ABC bound. Integer-only, dependency-free, and unsafe-free.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SurplusCertificate {
    pub a: u64,
    pub b: u64,
    pub c: u64,
    /// Distinct prime factors of c paired with their exact valuations.
    pub c_valuations: Vec<(u64, u32)>,
    pub radical_ab: u128,
    pub radical_abc: u128,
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

fn is_prime(n: u64) -> bool {
    if n < 2 { return false; }
    if n % 2 == 0 { return n == 2; }
    let mut d = 3_u64;
    while d <= n / d {
        if n % d == 0 { return false; }
        d += 2;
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

/// Verify a primitive positive triple and construct its exact surplus record.
pub fn certify(a: u64, b: u64, c: u64) -> Result<SurplusCertificate, VerifyError> {
    if a == 0 || b == 0 || c == 0 { return Err(VerifyError::ZeroInput); }
    let sum = a.checked_add(b).ok_or(VerifyError::SumOverflow)?;
    if sum != c { return Err(VerifyError::SumMismatch); }
    if gcd(a, b) != 1 { return Err(VerifyError::NotCoprime); }

    let fa = factor_u64(a).ok_or(VerifyError::InvalidPrimeSupport)?;
    let fb = factor_u64(b).ok_or(VerifyError::InvalidPrimeSupport)?;
    let fc = factor_u64(c).ok_or(VerifyError::InvalidPrimeSupport)?;
    let ra = radical_from_factors(&fa).ok_or(VerifyError::InvalidPrimeSupport)?;
    let rb = radical_from_factors(&fb).ok_or(VerifyError::InvalidPrimeSupport)?;
    let rc = radical_from_factors(&fc).ok_or(VerifyError::InvalidPrimeSupport)?;
    let radical_ab = ra.checked_mul(rb).ok_or(VerifyError::ArithmeticOverflow)?;
    let radical_abc = radical_ab.checked_mul(rc).ok_or(VerifyError::ArithmeticOverflow)?;
    let surplus_c = surplus_from_factors(&fc).ok_or(VerifyError::ArithmeticOverflow)?;

    let lhs = u128::from(c).checked_mul(radical_ab)
        .ok_or(VerifyError::ArithmeticOverflow)?;
    let rhs = surplus_c.checked_mul(radical_abc)
        .ok_or(VerifyError::ArithmeticOverflow)?;
    if lhs != rhs { return Err(VerifyError::InvalidPrimeSupport); }

    Ok(SurplusCertificate {
        a, b, c, c_valuations: fc, radical_ab, radical_abc, surplus_c,
    })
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
    // Public certificate fields are untrusted input: replay the source triple
    // and compare every derived field before using the claimed products.
    if certify(cert.a, cert.b, cert.c).ok().as_ref() != Some(cert) { return None; }
    let left = cert.surplus_c.checked_pow(s)?;
    let right = multiplier
        .checked_mul(cert.radical_ab.checked_pow(s)?)?
        .checked_mul(cert.radical_abc.checked_pow(r)?)?;
    Some(left < right)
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
        assert_eq!(cert.radical_abc, 30);
        assert_eq!(cert.surplus_c, 64);
        assert_eq!(128_u128 * cert.radical_ab, cert.surplus_c * cert.radical_abc);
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
                    cert.surplus_c * cert.radical_abc
                );
                accepted += 1;
            }
        }
        assert_eq!(accepted, 3931);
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
