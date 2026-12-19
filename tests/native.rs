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
    // Verified against seeded java.util.SplittableRandom streams.
    assert_eq!(noise32(0, 0), 0x30f139dd);
    assert_eq!(noise32(1, 0), 0x62f7fae9);
    assert_eq!(noise32(2, 0), 0x9ab5225b);
    assert_eq!(noise32(1 << 32, 0), 0x08aa0d9d);
    assert_eq!(noise32(0, 1 << 32), 0x1358c202);
    assert_eq!(noise32(u64::MAX, 0), 0);
    assert_ne!(noise32(7, 0), noise32(7, 1 << 63));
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
        fill32(start, seed, &mut a);
        fill64(start, seed, &mut b);
        for j in 0..1024 {
            let pos = start.wrapping_add(j as u64);
            assert_eq!(a[j], noise32(pos, seed));
            assert_eq!(b[j], noise64(pos, seed));
            assert_eq!(unit_f32(a[j]), sample_f32(pos, seed));
            assert_eq!(unit_f64(b[j]), sample_f64(pos, seed));
        }
    }
}

#[test]
fn saved_cursors_reproduce_mixed_draws_and_wraparound() {
    for seed in [0u64, 42, 0xa55a_1234_6789_abcd, u64::MAX] {
        let mut a = Rng32::new(seed);
        let mut b = Rng64::new(seed);
        assert_eq!((a.position(), b.position()), (0, 0));
        a.seek(u64::MAX - 1);
        b.seek(u64::MAX - 1);
        let snapshot32 = (a.seed(), a.position());
        let snapshot64 = (b.seed(), b.position());
        assert_eq!(a.at(29), noise32(29, seed));
        assert_eq!(b.at(29), noise64(29, seed));
        a.fill(&mut []);
        b.fill(&mut []);
        assert_eq!(a.next_u32(), noise32(u64::MAX - 1, seed));
        assert_eq!(b.next_u64(), noise64(u64::MAX - 1, seed));
        assert_eq!(a.next_f32(), sample_f32(u64::MAX, seed));
        assert_eq!(b.next_f64(), sample_f64(u64::MAX, seed));
        assert_eq!((a.position(), b.position()), (0, 0));
        let mut block32 = [0u32; 17];
        let mut block64 = [0u64; 17];
        a.fill(&mut block32);
        b.fill(&mut block64);
        assert_eq!((a.position(), b.position()), (17, 17));
        let mut restored_a = Rng32::new(snapshot32.0);
        let mut restored_b = Rng64::new(snapshot64.0);
        restored_a.seek(snapshot32.1);
        restored_b.seek(snapshot64.1);
        restored_a.skip(2);
        restored_b.skip(2);
        for i in 0..17 {
            assert_eq!(restored_a.next_u32(), block32[i]);
            assert_eq!(restored_b.next_u64(), block64[i]);
        }
        assert_eq!(restored_a.next_u32(), a.next_u32());
        assert_eq!(restored_b.next_u64(), b.next_u64());
    }
}

#[test]
fn two_skips_equal_wrapping_their_sum() {
    for (a, b) in [(0u64, 0u64), (129, 1), (u32::MAX as u64, 3), (u64::MAX, 56)] {
        let mut short = Rng32::new(9);
        let mut long = Rng64::new(9);
        short.seek(23);
        long.seek(23);
        short.skip(a);
        short.skip(b);
        long.skip(a);
        long.skip(b);
        let sum = a.wrapping_add(b);
        let expected = 23u64.wrapping_add(sum);
        assert_eq!(short.position(), expected);
        assert_eq!(long.position(), expected);
        assert_eq!(short.next_u32(), noise32(expected, 9));
        assert_eq!(long.next_u64(), noise64(expected, 9));
    }
}

fn parts(word: u64) -> portable32::Pair {
    (word as u32, (word >> 32) as u32)
}

#[test]
fn two_u32_words_match_the_full_counter() {
    let boundary = [
        0u64,
        1,
        0xffff,
        0x10000,
        0xffff_ffff,
        0x1_0000_0000,
        0x8000_0000_0000_0000,
        u64::MAX - 3,
        u64::MAX,
    ];
    for first in boundary {
        for seed in boundary {
            let mut actual = [0; 33];
            portable32::fill32(parts(first), parts(seed), &mut actual);
            let mut cursor = Rng32::from_position(seed, first);
            for (i, got) in actual.into_iter().enumerate() {
                let p = first.wrapping_add(i as u64);
                assert_eq!(got, cursor.next_u32());
                assert_eq!(got, portable32::noise32(parts(p), parts(seed)));
                assert_eq!(portable32::sample_f32(parts(p), parts(seed)), unit_f32(got));
            }
        }
    }
    for i in 0u64..1_048_576 {
        let p = noise64(i, 42);
        let s = noise64(i.wrapping_mul(31), u64::MAX);
        assert_eq!(portable32::noise32(parts(p), parts(s)), noise32(p, s));
    }
}
