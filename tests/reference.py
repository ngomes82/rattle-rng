"""Integer arithmetic oracle. Both output widths use unsigned 64-bit indices and seeds."""
from pathlib import Path
from struct import pack, unpack

MASK32 = (1 << 32) - 1
MASK64 = (1 << 64) - 1
GAMMA = 0x9E3779B97F4A7C15
FIXTURE = Path(__file__).with_name("vectors.csv")
SEEDS = (0, 1, 42, 0xD2A80A3F, 0xFEDCBA9876543210, MASK64)
POSITIONS = (0, 1, 2, 17, 65535, (1 << 31) - 1, 1 << 31, MASK32, 1 << 32,
             (1 << 32) + 1, 1 << 63, MASK64 - 1, MASK64)


def noise32(p, seed, step=GAMMA):
    """The unbounded nextInt() of a seeded JDK SplittableRandom."""
    x = (seed + (p + 1) * step) & MASK64
    for shift, m in ((33, 0x62A9D9ED799705F5), (28, 0xCB24D0A5C88C35B3)):
        x = ((x ^ (x >> shift)) * m) & MASK64
    return x >> 32


def noise64(p, seed, step=GAMMA):
    """Direct indexing into a SplitMix64 stream."""
    x = (seed + (p + 1) * step) & MASK64
    for shift, m in ((30, 0xBF58476D1CE4E5B9), (27, 0x94D049BB133111EB)):
        x = ((x ^ (x >> shift)) * m) & MASK64
    return x ^ (x >> 31)


def split(seed):
    """The counter and odd step for the first OpenJDK child."""
    z = (seed + 2 * GAMMA) & MASK64
    for m in (0xFF51AFD7ED558CCD, 0xC4CEB9FE1A85EC53):
        z = ((z ^ (z >> 33)) * m) & MASK64
    step = (z ^ (z >> 33)) | 1
    if (step ^ (step >> 1)).bit_count() < 24:
        step ^= 0xAAAAAAAAAAAAAAAA
    return noise64(0, seed), step


def single(word):
    return (word >> 8) / (1 << 24)


def double(word):
    return (word >> 11) / (1 << 53)


def values(pos, origin, step):
    a, b = noise32(pos, origin, step), noise64(pos, origin, step)
    f = unpack(">I", pack(">f", single(a)))[0]
    d = unpack(">Q", pack(">d", double(b)))[0]
    return f"{a},{f},{b},{d}"


def trace():
    lines = ["position,seed,u32,f32_bits,u64,f64_bits,split_u32,split_f32_bits,split_u64,split_f64_bits"]
    for seed in SEEDS:
        child = split(seed)
        for pos in POSITIONS:
            lines.append(f"{pos},{seed},{values(pos, seed, GAMMA)},{values(pos, *child)}")
    return ("\n".join(lines) + "\n").encode("ascii")


if __name__ == "__main__":
    import sys
    sys.stdout.buffer.write(trace())
