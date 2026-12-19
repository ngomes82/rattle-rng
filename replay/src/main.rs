// Run this same program under Rattle and with the native compatibility test.
use rattle_rng::{
    Rng32, Rng64, noise32, noise64, partition, portable32, sample_f32, sample_f64, unit_f32,
    unit_f64,
};
use std::thread;

fn vector(position: u64, seed: u64) {
    let short = noise32(position, seed);
    let long = noise64(position, seed);
    let single = sample_f32(position, seed).to_bits();
    let double = sample_f64(position, seed).to_bits();
    let p = (position as u32, (position >> 32) as u32);
    let s = (seed as u32, (seed >> 32) as u32);
    assert_eq!(portable32::noise32(p, s), short);
    assert_eq!(portable32::sample_f32(p, s).to_bits(), single);
    let mut a = Rng32::new(seed);
    let mut b = Rng64::new(seed);
    a.skip(position);
    b.skip(position);
    assert_eq!(a.at(position), short);
    assert_eq!(b.at(position), long);
    assert_eq!(a.next_u32(), short);
    assert_eq!(b.next_u64(), long);
    assert_eq!(a.position(), position.wrapping_add(1));
    assert_eq!(b.position(), position.wrapping_add(1));
    a.seek(position);
    b.seek(position);
    assert_eq!(a.next_f32().to_bits(), single);
    assert_eq!(b.next_f64().to_bits(), double);
    assert_eq!(a.position(), position.wrapping_add(1));
    assert_eq!(b.position(), position.wrapping_add(1));
    println!("{position},{seed},{short},{single},{long},{double}");
}

// Every worker writes only its slice. The last part of both streams wraps here.
fn replay(count: usize, workers: u32, first: u64, seed: u64) {
    let mut a = vec![0u32; count];
    let mut b = vec![0u64; count];
    thread::scope(|scope| {
        let mut left = &mut a[..];
        let mut right = &mut b[..];
        let mut cursor = 0u64;
        for worker in 0..workers {
            let (lo, hi) = partition(count as u64, worker, workers).unwrap();
            assert_eq!(lo, cursor);
            let len = (hi - lo) as usize;
            let (short, rest32) = left.split_at_mut(len);
            let (long, rest64) = right.split_at_mut(len);
            left = rest32;
            right = rest64;
            cursor = hi;
            if len > 0 {
                let at = first.wrapping_add(lo);
                scope.spawn(move || {
                    let mut a = Rng32::from_position(seed, at);
                    let mut b = Rng64::from_position(seed, at);
                    a.fill(short);
                    b.fill(long);
                    let end = first.wrapping_add(hi);
                    assert_eq!(a.position(), end);
                    assert_eq!(b.position(), end);
                });
            }
        }
        assert!(left.is_empty() && right.is_empty());
    });
    for i in 0..count {
        let p = first.wrapping_add(i as u64);
        assert_eq!(a[i], noise32(p, seed));
        assert_eq!(b[i], noise64(p, seed));
    }
}

fn main() {
    assert_eq!(unit_f32(0).to_bits(), 0);
    assert_eq!(unit_f32(u32::MAX).to_bits(), 0x3f7f_ffff);
    assert_eq!(unit_f64(0).to_bits(), 0);
    assert_eq!(unit_f64(u64::MAX).to_bits(), 0x3fef_ffff_ffff_ffff);
    assert!(partition(10, 0, 0).is_none());
    assert!(partition(10, 3, 3).is_none());
    assert_eq!(partition(u64::MAX, 1, 2), Some((u64::MAX / 2, u64::MAX)));
    for workers in [1u32, 2, 3, 7, 16] {
        replay(0, workers, 0, 0);
        replay(3, workers, 0, 42);
        replay(4099, workers, (1 << 32) - 19, 1 << 63);
        replay(65537, workers, u64::MAX - 12345, 0xfedc_ba98_7654_3210);
    }
    println!("position,seed,u32,f32_bits,u64,f64_bits");
    for seed in [0u64, 1, 42, 0xd2a8_0a3f, 0xfedc_ba98_7654_3210, u64::MAX] {
        for p in [
            0u64,
            1,
            2,
            17,
            65535,
            0x7fff_ffff,
            0x8000_0000,
            0xffff_ffff,
            0x1_0000_0000,
            0x1_0000_0001,
            0x8000_0000_0000_0000,
            u64::MAX - 1,
            u64::MAX,
        ] {
            vector(p, seed);
        }
    }
}
