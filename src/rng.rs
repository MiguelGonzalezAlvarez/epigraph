//! Deterministic SplitMix64 pseudorandom number generator with independent stream derivation.

/// A lightweight, portable, deterministic PRNG implementing SplitMix64.
///
/// Every 64-bit seed—including `0` and `u64::MAX`—produces a full-period sequence
/// with identical statistical quality and zero external dependencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// Creates a new generator seeded with `seed`.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Derives an independent child stream using a domain-separation `salt`.
    pub fn derive(&self, salt: u64) -> Self {
        let mut mixed = self
            .state
            .wrapping_add(salt.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Self {
            state: mixed ^ (mixed >> 31),
        }
    }

    /// Generates the next pseudorandom `u64`.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Generates a uniform floating-point number in `[0.0, 1.0)`.
    pub fn next_f64(&mut self) -> f64 {
        // Use the top 53 bits for exact IEEE 754 mantissa uniformity.
        let bits = self.next_u64() >> 11;
        (bits as f64) * (1.0 / ((1u64 << 53) as f64))
    }

    /// Generates an index in `0..upper`. Returns `0` when `upper == 0`.
    pub fn range_usize(&mut self, upper: usize) -> usize {
        if upper <= 1 {
            return 0;
        }
        let u = upper as u64;
        // Rejection sampling avoids modulo bias.
        let limit = u64::MAX - (u64::MAX % u);
        loop {
            let candidate = self.next_u64();
            if candidate < limit {
                return (candidate % u) as usize;
            }
        }
    }

    /// Generates a `u32` uniformly in `low..=high`. Swaps bounds if `low > high`.
    pub fn range_u32(&mut self, low: u32, high: u32) -> u32 {
        let (lo, hi) = if low <= high {
            (low, high)
        } else {
            (high, low)
        };
        let span = (hi - lo) as usize;
        if span == usize::MAX {
            return self.next_u64() as u32;
        }
        lo + self.range_usize(span + 1) as u32
    }

    /// Returns `true` with probability `p` (clamped to `[0.0, 1.0]`).
    pub fn chance(&mut self, p: f64) -> bool {
        if p <= 0.0 {
            return false;
        }
        if p >= 1.0 {
            return true;
        }
        self.next_f64() < p
    }

    /// Picks a random element from a non-empty slice.
    pub fn choose<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            None
        } else {
            let idx = self.range_usize(items.len());
            Some(&items[idx])
        }
    }

    /// Fisher-Yates shuffle in place.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        if items.len() <= 1 {
            return;
        }
        for i in (1..items.len()).rev() {
            let j = self.range_usize(i + 1);
            items.swap(i, j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_zero_and_max_are_distinct_and_non_degenerate() {
        let mut r0 = Rng::new(0);
        let mut rmax = Rng::new(u64::MAX);
        let s0: Vec<u64> = (0..8).map(|_| r0.next_u64()).collect();
        let smax: Vec<u64> = (0..8).map(|_| rmax.next_u64()).collect();
        assert_ne!(s0, smax);
        assert!(s0.iter().any(|&x| x != 0));
        assert!(smax.iter().any(|&x| x != u64::MAX));
    }

    #[test]
    fn derive_streams_are_deterministic_and_independent() {
        let root = Rng::new(42);
        let mut a1 = root.derive(1);
        let mut a2 = root.derive(1);
        let mut b = root.derive(2);
        assert_eq!(a1.next_u64(), a2.next_u64());
        assert_ne!(a1.next_u64(), b.next_u64());
    }

    #[test]
    fn unit_floats_and_ranges_stay_in_bounds() {
        let mut rng = Rng::new(999);
        for _ in 0..500 {
            let f = rng.next_f64();
            assert!((0.0..1.0).contains(&f));
            assert!(rng.range_usize(7) < 7);
            let n = rng.range_u32(10, 20);
            assert!((10..=20).contains(&n));
        }
        assert_eq!(rng.range_usize(0), 0);
        assert_eq!(rng.range_usize(1), 0);
        assert!(!rng.chance(0.0));
        assert!(rng.chance(1.0));
    }

    #[test]
    fn shuffle_preserves_elements() {
        let mut rng = Rng::new(12345);
        let mut values: Vec<usize> = (0..12).collect();
        rng.shuffle(&mut values);
        let mut sorted = values.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..12).collect::<Vec<_>>());
    }
}
