// Rust compatibility checks. The Rattle executable has its own threaded replay.
use rattle_rng::*;

#[test]
fn validate_every_f32_grid_point() {
    for i in 0..(1u32 << 24) {
        let a = unit_f32(i << 8);
        let b = unit_f32((i << 8) | 255);
        assert!(a >= 0.0 && a < 1.0);
        assert_eq!(a.to_bits(), b.to_bits());
        assert_eq!((a as f64) * 16777216.0, i as f64);
    }
}

#[test]
fn double_grid_boundaries_and_discarded_bits() {
    for bit in 0..=53 {
        let power = 1u64 << bit;
        for i in [power - 1, power, power + 1] {
            if i >= (1u64 << 53) {
                continue;
            }
            let a = unit_f64(i << 11);
            let b = unit_f64((i << 11) | 2047);
            assert!(a >= 0.0 && a < 1.0);
            assert_eq!(a.to_bits(), b.to_bits());
            assert_eq!((a * 9007199254740992.0) as u64, i);
        }
    }
}

#[test]
fn worker_intervals_and_max_products() {
    for n in [0u64, 1, 2, 7, 257, 1023, 1024, 1025, 1 << 32, u64::MAX] {
        for w in 1..=97 {
            let mut cursor = 0;
            for i in 0..w {
                let (lo, hi) = partition(n, i, w).unwrap();
                assert_eq!(cursor, lo);
                assert!(lo <= hi && hi <= n);
                assert!(hi - lo == n / w as u64 || hi - lo == n.div_ceil(w as u64));
                cursor = hi;
            }
            assert_eq!(n, cursor);
            assert_eq!(partition(n, w, w), None);
        }
    }
    let last = partition(u64::MAX, u32::MAX - 1, u32::MAX).unwrap();
    assert_eq!(last, (u64::MAX - 4294967297, u64::MAX));
}

#[test]
fn known_answers_and_high_bits() {
    assert_eq!(noise32(1, 0), 0xc895cb1d);
    assert_eq!(noise32(0, 0xd2a80a3f), 0xc895cb1d);
    assert_eq!(noise64(0, 0), 0xe220a8397b1dcdaf);
    assert_eq!(noise64(1, 0), 0x6e789e6aa1b965f4);
    assert_eq!(noise64(1 << 32, 0), 0x46093cf9861ec2e4);
    assert_ne!(noise64(7, 0), noise64(7, 1 << 63));
    assert_eq!(noise64(u64::MAX, 0), 0);
}

#[test]
fn a_million_draws_in_reverse_block_order() {
    let mut a = [0u32; 1024];
    let mut b = [0u64; 1024];
    let seed = 0xca11_9876_dead_beef_u64;
    let first = u64::MAX - 432100;
    // An extra empty slice is legal at any offset.
    fill32(0, 0, &mut []);
    fill64(0, 0, &mut []);
    for block in (0u64..1024).rev() {
        let start = first.wrapping_add(block * 1024);
        fill32(start as u32, seed as u32, &mut a);
        fill64(start, seed, &mut b);
        for j in 0..1024 {
            let pos = start.wrapping_add(j as u64);
            assert_eq!(a[j], noise32(pos as u32, seed as u32));
            assert_eq!(b[j], noise64(pos, seed));
            assert_eq!(unit_f32(a[j]), sample_f32(pos as u32, seed as u32));
            assert_eq!(unit_f64(b[j]), sample_f64(pos, seed));
        }
    }
}
