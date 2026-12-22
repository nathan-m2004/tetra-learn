use crate::piece::Piece;

/// Lightweight deterministic SplitMix64 PRNG (zero external dependencies, WASM-friendly).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub const fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    #[inline]
    pub fn gen_range(&mut self, upper: usize) -> usize {
        (self.next_u64() as usize) % upper
    }
}

/// Standard 7-bag piece generator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BagGenerator {
    rng: Rng,
    bag: [Piece; 7],
    index: usize,
}

impl BagGenerator {
    pub fn new(seed: u64) -> Self {
        let mut gen = Self {
            rng: Rng::new(seed),
            bag: Piece::ALL,
            index: 7,
        };
        gen.refill();
        gen
    }

    fn refill(&mut self) {
        self.bag = Piece::ALL;
        for i in (1..7).rev() {
            let j = self.rng.gen_range(i + 1);
            self.bag.swap(i, j);
        }
        self.index = 0;
    }

    pub fn next_piece(&mut self) -> Piece {
        if self.index >= 7 {
            self.refill();
        }
        let p = self.bag[self.index];
        self.index += 1;
        p
    }

    /// Generates a full shuffled 7-bag array.
    pub fn next_bag(&mut self) -> [Piece; 7] {
        let mut bag = Piece::ALL;
        for i in (1..7).rev() {
            let j = self.rng.gen_range(i + 1);
            bag.swap(i, j);
        }
        bag
    }

    /// Generates a shuffled 7-bag that satisfies `predicate` (with bounded fallback).
    pub fn next_bag_matching<F>(&mut self, mut predicate: F) -> [Piece; 7]
    where
        F: FnMut(&[Piece; 7]) -> bool,
    {
        for _ in 0..2048 {
            let bag = self.next_bag();
            if predicate(&bag) {
                return bag;
            }
        }
        self.next_bag()
    }
}
