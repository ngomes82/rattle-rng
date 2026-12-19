//! One key per logical stream. Distribute indices, never worker-dependent seeds.
use crate::{counter, mix32, mix64, noise64, start, unit_f32, unit_f64};

/// Immutable parameters of a SplitMix stream. Recreate with the same
/// constructor and seed on every machine.
#[derive(Clone, Copy)]
pub struct SplitMix {
    seed: u64,
    origin: u64,
    step: u64,
}

// OpenJDK SplittableRandom.mixGamma. The low bit is always one, including
// after the transition-count correction, so the counter visits every state.
fn mix_gamma(x: u64) -> u64 {
    let a = (x ^ (x >> 33)).wrapping_mul(0xff51_afd7_ed55_8ccd);
    let b = (a ^ (a >> 33)).wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    let step = (b ^ (b >> 33)) | 1;
    if (step ^ (step >> 1)).count_ones() < 24 {
        step ^ 0xaaaa_aaaa_aaaa_aaaa
    } else {
        step
    }
}

impl SplitMix {
    /// Recommended for simulation. Matches new SplittableRandom(seed).split().
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            origin: noise64(0, seed),
            step: mix_gamma(start(1, seed)),
        }
    }

    /// Fixed-increment root stream for replay and reference comparisons.
    pub fn root(seed: u64) -> Self {
        Self {
            seed,
            origin: seed,
            step: 0x9e37_79b9_7f4a_7c15,
        }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    #[inline]
    pub fn noise32(&self, position: u64) -> u32 {
        mix32(counter(position, self.origin, self.step))
    }

    #[inline]
    pub fn noise64(&self, position: u64) -> u64 {
        mix64(counter(position, self.origin, self.step))
    }

    pub fn sample_f32(&self, position: u64) -> f32 {
        unit_f32(self.noise32(position))
    }

    pub fn sample_f64(&self, position: u64) -> f64 {
        unit_f64(self.noise64(position))
    }

    pub fn fill32(&self, first: u64, out: &mut [u32]) {
        let mut state = counter(first, self.origin, self.step);
        for word in out.iter_mut() {
            *word = mix32(state);
            state = state.wrapping_add(self.step);
        }
    }

    pub fn fill64(&self, first: u64, out: &mut [u64]) {
        let mut state = counter(first, self.origin, self.step);
        for word in out.iter_mut() {
            *word = mix64(state);
            state = state.wrapping_add(self.step);
        }
    }
}

macro_rules! stream {
    ($name:ident, $cursor:ident, $word:ty, $float:ty, $next:ident, $sample:ident,
     $noise:ident, $draw:ident, $fill:ident, $unit:ident) => {
        pub struct $name {
            stream: SplitMix,
            position: u64,
        }

        impl SplitMix {
            /// Start a cursor on this stream at the supplied global position.
            pub fn $cursor(&self, position: u64) -> $name {
                $name {
                    stream: *self,
                    position,
                }
            }
        }

        impl $name {
            /// Start the fixed-increment root at position zero (preview 2).
            pub fn new(seed: u64) -> Self {
                Self::from_position(seed, 0)
            }

            /// Resume the fixed-increment root at its next global index.
            pub fn from_position(seed: u64, position: u64) -> Self {
                SplitMix::root(seed).$cursor(position)
            }

            pub fn seed(&self) -> u64 {
                self.stream.seed()
            }

            /// The original key, including its initialization mode.
            pub fn stream(&self) -> SplitMix {
                self.stream
            }

            /// Index of the word the next draw will read.
            pub fn position(&self) -> u64 {
                self.position
            }

            /// Read an absolute position without moving the cursor.
            pub fn at(&self, position: u64) -> $word {
                self.stream.$noise(position)
            }

            pub fn seek(&mut self, position: u64) {
                self.position = position;
            }

            /// Skip count words in constant time, wrapping the position.
            pub fn skip(&mut self, count: u64) {
                crate::skip(&mut self.position, count);
            }

            pub fn $next(&mut self) -> $word {
                crate::$draw(&mut self.position, self.stream.origin, self.stream.step)
            }

            /// Consume exactly one word and return a value in [0, 1).
            pub fn $sample(&mut self) -> $float {
                crate::$unit(self.$next())
            }

            /// Consume one word per slot. An empty destination changes nothing.
            pub fn fill(&mut self, out: &mut [$word]) {
                self.stream.$fill(self.position, out);
                self.skip(out.len() as u64);
            }
        }
    };
}

stream!(
    Rng32, rng32, u32, f32, next_u32, next_f32, noise32, draw32, fill32, unit_f32
);
stream!(
    Rng64, rng64, u64, f64, next_u64, next_f64, noise64, draw64, fill64, unit_f64
);
