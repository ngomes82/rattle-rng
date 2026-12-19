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

#[inline]
fn start(position: Pair, seed: Pair) -> Pair {
    add(seed, mul(add(position, (1, 0)), GAMMA))
}

#[inline]
fn mix(x: Pair) -> u32 {
    let first = (x.0 ^ (x.1 >> 1), x.1);
    let a = mul(first, (0x7997_05f5, 0x62a9_d9ed));
    let second = (a.0 ^ (a.0 >> 28) ^ (a.1 << 4), a.1 ^ (a.1 >> 28));
    mul(second, (0xc88c_35b3, 0xcb24_d0a5)).1
}

#[inline]
pub fn noise32(position: Pair, seed: Pair) -> u32 {
    mix(start(position, seed))
}

#[inline]
pub fn sample_f32(position: Pair, seed: Pair) -> f32 {
    crate::unit_f32(noise32(position, seed))
}

pub fn fill32(first: Pair, seed: Pair, out: &mut [u32]) {
    let mut state = start(first, seed);
    for word in out.iter_mut() {
        *word = mix(state);
        state = add(state, GAMMA);
    }
}
