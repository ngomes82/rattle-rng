// Run this same program under Rattle and with the native compatibility test.
use rattle_rng::{
    Rng32, Rng64, SplitMix, noise32, noise64, partition, portable32, sample_f32, sample_f64,
    unit_f32, unit_f64,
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
    let key = SplitMix::new(seed);
    let worker = portable32::SplitMix::new(s);
    let x = key.noise32(position);
    let y = key.noise64(position);
    let f = key.rng32(position).next_f32().to_bits();
    let d = key.rng64(position).next_f64().to_bits();
    let mut cursor = worker.rng32((0, 0));
    cursor.skip(p);
    assert_eq!(cursor.next_u32(), x);
    cursor.seek(p);
    assert_eq!(cursor.next_f32().to_bits(), f);
    assert_eq!(worker.noise32(p), x);
    assert_eq!(worker.sample_f32(p).to_bits(), f);
    println!("{position},{seed},{short},{single},{long},{double},{x},{f},{y},{d}");
}

// Every worker writes only its slice. The last part of both streams wraps here.
fn replay(count: usize, workers: u32, first: u64, key: SplitMix) {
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
                    let mut a = key.rng32(at);
                    let mut b = key.rng64(at);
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
        assert_eq!(a[i], key.noise32(p));
        assert_eq!(b[i], key.noise64(p));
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
        for (count, first, seed) in [
            (0, 0, 0),
            (3, 0, 42),
            (4099, (1 << 32) - 19, 1 << 63),
            (65537, u64::MAX - 12345, 0xfedc_ba98_7654_3210),
        ] {
            replay(count, workers, first, SplitMix::new(seed));
            replay(count, workers, first, SplitMix::root(seed));
        }
    }
    println!(
        "position,seed,u32,f32_bits,u64,f64_bits,split_u32,split_f32_bits,split_u64,split_f64_bits"
    );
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
