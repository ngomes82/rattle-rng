// Raw little-endian u32 words for PractRand or Dieharder. No header or EOF.
use rattle_rng::SplitMix;
use std::io::{self, ErrorKind, Write};

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let first = args
        .next()
        .map_or(0, |x| x.parse().expect("expected a u64 position"));
    let seed = args
        .next()
        .map_or(0, |x| x.parse().expect("expected a u64 seed"));
    let stream = match args.next().as_deref() {
        None => SplitMix::root(seed),
        Some("split") if args.next().is_none() => SplitMix::new(seed),
        _ => panic!("usage: feed32 [position [seed [split]]]"),
    };
    let mut rng = stream.rng32(first);
    let mut words = [0u32; 16384];
    let mut buf = [0u8; 65536];
    let mut out = io::stdout().lock();
    loop {
        rng.fill(&mut words);
        for (word, bytes) in words.iter().zip(buf.chunks_exact_mut(4)) {
            bytes.copy_from_slice(&word.to_le_bytes());
        }
        match out.write_all(&buf) {
            Ok(()) => (),
            Err(e) if e.kind() == ErrorKind::BrokenPipe => return Ok(()),
            Err(e) => return Err(e),
        }
    }
}
