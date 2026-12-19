use rattle_rng::*;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout());
    for j in 0..16u64 {
        let seed = 0xc000003400000001u64.wrapping_mul(j);
        let base = 0x80000000ffff8000u64.wrapping_mul(j);
        for i in 0..65536u64 {
            let p = base.wrapping_add(i);
            out.write_all(&noise32(p, seed).to_ne_bytes())?;
            out.write_all(&noise64(p, seed).to_ne_bytes())?;
            out.write_all(&sample_f32(p, seed).to_ne_bytes())?;
            out.write_all(&sample_f64(p, seed).to_ne_bytes())?;
        }
    }
    out.flush()
}
