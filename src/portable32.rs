//! SplitMix32 for kernels with only 32-bit integer operations.
//! Every pair is (low, high), independent of memory byte order.
//! For a single-word index or seed use (value, 0).

pub type Pair = (u32, u32);
const GAMMA: Pair = (0x7f4a_7c15, 0x9e37_79b9);

#[inline]
fn add(a: Pair, b: Pair) -> Pair {
    let (lo, carry) = a.0.overflowing_add(b.0);
    (lo, a.1.wrapping_add(b.1).wrapping_add(carry as u32))
}

// Carry the 16-bit partial products in two steps so no sum overflows.
#[inline]
fn mul_high(a: u32, b: u32) -> u32 {
    let (al, ah) = (a & 0xffff, a >> 16);
    let (bl, bh) = (b & 0xffff, b >> 16);
    let t = ah * bl + ((al * bl) >> 16);
    let u = al * bh + (t & 0xffff);
    ah * bh + (t >> 16) + (u >> 16)
}

#[inline]
fn mul(a: Pair, b: Pair) -> Pair {
    let hi = mul_high(a.0, b.0)
        .wrapping_add(a.0.wrapping_mul(b.1))
        .wrapping_add(a.1.wrapping_mul(b.0));
    (a.0.wrapping_mul(b.0), hi)
}

// XOR a pair with itself shifted right by k, for 0 < k < 32.
#[inline]
fn fold(x: Pair, k: u32) -> Pair {
    (x.0 ^ (x.0 >> k) ^ (x.1 << (32 - k)), x.1 ^ (x.1 >> k))
}

#[inline]
fn fold33(x: Pair) -> Pair {
    (x.0 ^ (x.1 >> 1), x.1)
}

#[inline]
fn mix(x: Pair) -> u32 {
    let a = mul(fold33(x), (0x7997_05f5, 0x62a9_d9ed));
    mul(fold(a, 28), (0xc88c_35b3, 0xcb24_d0a5)).1
}

fn mix64(x: Pair) -> Pair {
    let a = mul(fold(x, 30), (0x1ce4_e5b9, 0xbf58_476d));
    let b = mul(fold(a, 27), (0x1331_11eb, 0x94d0_49bb));
    fold(b, 31)
}

fn mix_gamma(x: Pair) -> Pair {
    let a = mul(fold33(x), (0xed55_8ccd, 0xff51_afd7));
    let b = mul(fold33(a), (0x1a85_ec53, 0xc4ce_b9fe));
    let (lo, hi) = fold33(b);
    let step = (lo | 1, hi);
    let changes = fold(step, 1);
    if changes.0.count_ones() + changes.1.count_ones() < 24 {
        (step.0 ^ 0xaaaa_aaaa, step.1 ^ 0xaaaa_aaaa)
    } else {
        step
    }
}

/// The same stream parameters as crate::SplitMix, computed in u32 arithmetic.
#[derive(Clone, Copy)]
pub struct SplitMix {
    seed: Pair,
    origin: Pair,
    step: Pair,
}

impl SplitMix {
    pub fn new(seed: Pair) -> Self {
        let first = add(seed, GAMMA);
        Self {
            seed,
            origin: mix64(first),
            step: mix_gamma(add(first, GAMMA)),
        }
    }

    pub fn root(seed: Pair) -> Self {
        Self {
            seed,
            origin: seed,
            step: GAMMA,
        }
    }

    pub fn seed(&self) -> Pair {
        self.seed
    }

    fn start(&self, position: Pair) -> Pair {
        add(self.origin, mul(add(position, (1, 0)), self.step))
    }

    pub fn noise32(&self, position: Pair) -> u32 {
        mix(self.start(position))
    }

    pub fn sample_f32(&self, position: Pair) -> f32 {
        crate::unit_f32(self.noise32(position))
    }

    pub fn fill32(&self, first: Pair, out: &mut [u32]) {
        self.rng32(first).fill(out);
    }

    pub fn rng32(&self, position: Pair) -> Rng32 {
        Rng32 {
            stream: *self,
            position,
            counter: self.start(position),
        }
    }
}

/// The next counter is cached to avoid a pair multiplication per draw.
/// The stream and position alone suffice to resume.
pub struct Rng32 {
    stream: SplitMix,
    position: Pair,
    counter: Pair,
}

impl Rng32 {
    /// Fixed-increment root. Use SplitMix::new(seed).rng32((0, 0)) for a child.
    pub fn new(seed: Pair) -> Self {
        Self::from_position(seed, (0, 0))
    }

    pub fn from_position(seed: Pair, position: Pair) -> Self {
        SplitMix::root(seed).rng32(position)
    }

    pub fn seed(&self) -> Pair {
        self.stream.seed()
    }

    pub fn stream(&self) -> SplitMix {
        self.stream
    }

    pub fn position(&self) -> Pair {
        self.position
    }

    pub fn at(&self, position: Pair) -> u32 {
        self.stream.noise32(position)
    }

    pub fn seek(&mut self, position: Pair) {
        self.position = position;
        self.counter = self.stream.start(position);
    }

    pub fn skip(&mut self, count: Pair) {
        self.seek(add(self.position, count));
    }

    pub fn next_u32(&mut self) -> u32 {
        let word = mix(self.counter);
        self.counter = add(self.counter, self.stream.step);
        self.position = add(self.position, (1, 0));
        word
    }

    pub fn next_f32(&mut self) -> f32 {
        crate::unit_f32(self.next_u32())
    }

    pub fn fill(&mut self, out: &mut [u32]) {
        for word in out.iter_mut() {
            *word = self.next_u32();
        }
    }
}

#[inline]
pub fn noise32(position: Pair, seed: Pair) -> u32 {
    SplitMix::root(seed).noise32(position)
}

#[inline]
pub fn sample_f32(position: Pair, seed: Pair) -> f32 {
    SplitMix::root(seed).sample_f32(position)
}

pub fn fill32(first: Pair, seed: Pair, out: &mut [u32]) {
    SplitMix::root(seed).fill32(first, out)
}
