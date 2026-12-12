//! Test-only CPython-compatible integer-seeded MT19937 for CIPC204C fixtures.
//! This mirrors CPython's random.Random integer seed path, getrandbits(k),
//! and _randbelow(n); it is not used by production code.

const N: usize = 624;
const M: usize = 397;

#[derive(Clone)]
pub(crate) struct PythonRandom {
    state: [u32; N],
    index: usize,
}

impl PythonRandom {
    pub(crate) fn from_u64(seed: u64) -> Self {
        let mut rng = Self {
            state: [0; N],
            index: N,
        };
        rng.state[0] = 19_650_218;
        for i in 1..N {
            let previous = rng.state[i - 1] ^ (rng.state[i - 1] >> 30);
            rng.state[i] = 1_812_433_253_u32
                .wrapping_mul(previous)
                .wrapping_add(i as u32);
        }

        // CPython converts a positive PyLong seed to little-endian u32 words.
        let mut key = vec![seed as u32];
        if seed >> 32 != 0 {
            key.push((seed >> 32) as u32);
        }
        let mut i = 1_usize;
        let mut j = 0_usize;
        for _ in 0..N.max(key.len()) {
            let previous = rng.state[i - 1] ^ (rng.state[i - 1] >> 30);
            rng.state[i] = (rng.state[i]
                ^ previous.wrapping_mul(1_664_525))
                .wrapping_add(key[j])
                .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= N {
                rng.state[0] = rng.state[N - 1];
                i = 1;
            }
            if j >= key.len() {
                j = 0;
            }
        }
        for _ in 0..N - 1 {
            let previous = rng.state[i - 1] ^ (rng.state[i - 1] >> 30);
            rng.state[i] = (rng.state[i]
                ^ previous.wrapping_mul(1_566_083_941))
                .wrapping_sub(i as u32);
            i += 1;
            if i >= N {
                rng.state[0] = rng.state[N - 1];
                i = 1;
            }
        }
        rng.state[0] = 0x8000_0000;
        rng.index = N;
        rng
    }

    fn twist(&mut self) {
        for i in 0..N {
            let y = (self.state[i] & 0x8000_0000)
                | (self.state[(i + 1) % N] & 0x7fff_ffff);
            let mut value = self.state[(i + M) % N] ^ (y >> 1);
            if y & 1 != 0 {
                value ^= 0x9908_b0df;
            }
            self.state[i] = value;
        }
        self.index = 0;
    }

    pub(crate) fn next_u32(&mut self) -> u32 {
        if self.index >= N {
            self.twist();
        }
        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }

    /// CPython getrandbits(k), for 1 <= k <= 32.
    pub(crate) fn getrandbits(&mut self, bits: u32) -> u32 {
        assert!((1..=32).contains(&bits));
        self.next_u32() >> (32 - bits)
    }

    /// CPython's _randbelow(n): k = n.bit_length(), with rejection.
    pub(crate) fn randbelow(&mut self, upper: u32) -> u32 {
        assert!(upper > 0);
        let bits = u32::BITS - upper.leading_zeros();
        loop {
            let value = self.getrandbits(bits);
            if value < upper {
                return value;
            }
        }
    }

    pub(crate) fn choice_index(&mut self, length: u32) -> u32 {
        self.randbelow(length)
    }
}

#[cfg(test)]
mod tests {
    use super::PythonRandom;

    #[test]
    fn getrandbits_matches_cpython_word_order_and_tempering() {
        let mut rng = PythonRandom::from_u64(590_043_046_721);
        let expected = [
            4_234_538_378,
            3_955_220_340,
            3_181_450_985,
            1_355_299_844,
            4_146_737_491,
        ];
        for value in expected {
            assert_eq!(rng.getrandbits(32), value);
        }
    }

    #[test]
    fn integer_seed_and_randbelow_match_cpython_reference() {
        let mut rng = PythonRandom::from_u64(590_043_046_721);
        let bounds = [27, 27, 27, 10, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27, 27];
        let expected = [23, 10, 0, 0, 17, 17, 15, 22, 7, 16, 17, 13, 21, 14, 26];
        for (bound, value) in bounds.into_iter().zip(expected) {
            assert_eq!(rng.randbelow(bound), value);
        }
    }

    #[test]
    fn choice_uses_the_same_bounded_index_operation() {
        let mut rng = PythonRandom::from_u64(590_043_046_721);
        assert_eq!(rng.choice_index(9), 5);
        assert_eq!(rng.choice_index(9), 0);
        assert_eq!(rng.choice_index(9), 0);
    }
}
