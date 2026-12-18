// Rattle's Rust dialect. The integer specification lives in src/lib.rt.
// Scale the top bits only. Casting a full word first can round it up to 1.
use crate::{mix32, mix64, noise32, noise64, numerator24, numerator53, start32, start64};

/// Convert one u32 to a binary32 in [0, 1). Zero is possible.
#[inline]
pub fn unit_f32(word: u32) -> f32 {
    (numerator24(word) as f32) / 16_777_216.0f32
}

/// Convert one u64 to a binary64 in [0, 1). Zero is possible.
#[inline]
pub fn unit_f64(word: u64) -> f64 {
    (numerator53(word) as f64) / 9_007_199_254_740_992.0f64
}

#[inline]
pub fn sample_f32(position: u32, seed: u32) -> f32 {
    unit_f32(noise32(position, seed))
}

#[inline]
pub fn sample_f64(position: u64, seed: u64) -> f64 {
    unit_f64(noise64(position, seed))
}

/// Write consecutive SquirrelNoise5 words. Positions wrap modulo 2^32.
pub fn fill32(first: u32, seed: u32, out: &mut [u32]) {
    let mut state = start32(first, seed);
    for word in out.iter_mut() {
        *word = mix32(state);
        state = state.wrapping_add(0xd2a8_0a3f);
    }
}

/// Write consecutive indexed SplitMix64 words. Positions wrap modulo 2^64.
pub fn fill64(first: u64, seed: u64, out: &mut [u64]) {
    let mut state = start64(first, seed);
    for word in out.iter_mut() {
        *word = mix64(state);
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    }
}

/// Return the half-open offsets [begin, end) for a zero-based worker.
/// A valid worker can receive an empty interval. The products use at most 96 bits.
pub fn partition(count: u64, worker: u32, workers: u32) -> Option<(u64, u64)> {
    if worker >= workers {
        return None;
    }
    let n = count as u128;
    let k = worker as u128;
    let w = workers as u128;
    Some(((n * k / w) as u64, (n * (k + 1) / w) as u64))
}
