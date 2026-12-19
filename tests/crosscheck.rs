use rattle_rng::*;
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let split = std::env::args().nth(1).as_deref() == Some("split");
    let mut out = io::BufWriter::new(io::stdout());
    for j in 0..16u64 {
        let seed = 0xc000003400000001u64.wrapping_mul(j);
        let (key, base) = if split {
            (SplitMix::new(seed), 0)
        } else {
            (SplitMix::root(seed), 0x80000000ffff8000u64.wrapping_mul(j))
        };
        for i in 0..65536u64 {
            let p = base.wrapping_add(i);
            out.write_all(&key.noise32(p).to_ne_bytes())?;
            out.write_all(&key.noise64(p).to_ne_bytes())?;
            out.write_all(&key.sample_f32(p).to_ne_bytes())?;
            out.write_all(&key.sample_f64(p).to_ne_bytes())?;
        }
    }
    out.flush()
}
