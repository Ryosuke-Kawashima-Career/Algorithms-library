struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        assert!(seed != 0, "seed must be non-zero");
        Self { state: seed }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    /// Random usize in [0, n)
    #[inline]
    fn gen_range(&mut self, n: usize) -> usize {
        (self.next_u64() as usize) % n
    }

    /// Random usize in [0, n] (inclusive)
    #[inline]
    fn gen_inclusive(&mut self, n: usize) -> usize {
        (self.next_u64() as usize) % (n + 1)
    }

    /// Random f64 in [0.0, 1.0) — handy for simulated annealing
    #[inline]
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

impl XorShift64 {
    /// Random usize in [0, n) without division
    #[inline]
    fn gen_range_fast(&mut self, n: usize) -> usize {
        ((self.next_u64() as u128 * n as u128) >> 64) as usize
    }
}

impl XorShift64 {
    /// Strictly uniform random usize in [0, n)
    #[inline]
    fn gen_range_unbiased(&mut self, n: u64) -> u64 {
        assert!(n > 0);
        // Threshold = (2^64) % n = (-n) % n using wrapping arithmetic
        let threshold = n.wrapping_neg() % n;
        loop {
            let x = self.next_u64();
            if x >= threshold {
                return x % n;
            }
        }
    }
}

struct XorShift128 {
    x: u32,
    y: u32,
    z: u32,
    w: u32,
}

impl XorShift128 {
    fn new(seed: u32) -> Self {
        assert!(seed != 0);
        Self {
            x: 123456789,
            y: 362436069,
            z: 521288629,
            w: seed,
        }
    }

    #[inline]
    fn next_u32(&mut self) -> u32 {
        let t = self.x ^ (self.x << 11);
        self.x = self.y;
        self.y = self.z;
        self.z = self.w;
        self.w = (self.w ^ (self.w >> 19)) ^ (t ^ (t >> 8));
        self.w
    }

    /// Random usize in [0, n)
    #[inline]
    fn gen_range(&mut self, n: usize) -> usize {
        ((self.next_u32() as u64 * n as u64) >> 32) as usize
    }
}

// min..max
#[allow(dead_code)]
fn range(rng_num: u32, min_num: usize, max_num: usize) -> usize {
    min_num + rng_num as usize % (max_num - min_num)
}
fn rangei(rng_num: u32, min_num: i64, max_num: i64) -> i64 {
    min_num + rng_num as i64 % (max_num - min_num)
}
#[allow(dead_code)]
fn rangef(rng_num: u32, min_num: usize, max_num: usize) -> f64 {
    // rng: 0..1
    let rng = (rng_num as f64) / (u32::MAX as f64);
    min_num as f64 + (rng * ((max_num - min_num) as f64))
}

/*
    let mut xor = xorshift();
    // index range: 1..n
    let mut idx: usize = range(xor(), 1, n);
    // rangef: 0..1
    if adoption_rate > rangef(xor(), 0, 1) {}
*/
#[allow(dead_code)]
fn xorshift() -> Box<dyn FnMut() -> u32> {
    let mut y = 2463534242;
    Box::new(move || {
        y = y ^ (y << 13);
        y = y ^ (y >> 17);
        y = y ^ (y << 5);
        y
    })
}
