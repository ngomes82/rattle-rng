use rattle_rng::*;
use std::io::{self, Write};
fn main() {
    let mut out = io::BufWriter::new(io::stdout());
    for j in 0..16u64 {
        let seed = 0xc000003400000001u64.wrapping_mul(j);
        for i in 0..65536u32 {
            let p = i
                .wrapping_mul(j as u32)
                .wrapping_mul(0x7fffffff)
                .wrapping_add(i);
            out.write_all(&noise32(p, seed as u32).to_ne_bytes())
                .unwrap();
            out.write_all(&noise64(i as u64, seed).to_ne_bytes())
                .unwrap();
            out.write_all(&sample_f32(p, seed as u32).to_ne_bytes())
                .unwrap();
            out.write_all(&sample_f64(i as u64, seed).to_ne_bytes())
                .unwrap();
        }
    }
}
